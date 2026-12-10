// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Alesson Lucas Oliveira de Queiroz. Terms: LICENSE and NOTICE.md.
//! Every example and every book block, shown in each of the three
//! languages, plays the same events; and going to another language and back
//! gives the same text.
//!
//! "The same text" is the piece with its keywords in one language: a piece
//! that mixes `toca` and `toque` comes back with one of them. Nothing else
//! changes: names, notes, numbers, comments and spaces stay as written.

use aratu::compile;
use aratu::diag::Lang;
use aratu::schedule::{Options, render};
use aratu::translate::{languages, translate};
use std::path::{Path, PathBuf};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn blocks(md: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut code: Option<String> = None;
    for line in md.lines() {
        match &mut code {
            None if line.trim_start().starts_with("```aratu") => code = Some(String::new()),
            None => {}
            Some(_) if line.trim_start().starts_with("```") => out.extend(code.take()),
            Some(c) => {
                c.push_str(line);
                c.push('\n');
            }
        }
    }
    out
}

fn markdown(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for e in entries {
        let p = e.unwrap().path();
        if p.is_dir() {
            markdown(&p, out);
        } else if p.extension().is_some_and(|x| x == "md") {
            out.push(p);
        }
    }
}

fn pieces() -> Vec<(String, String)> {
    let mut out = Vec::new();
    for e in std::fs::read_dir(root().join("examples")).unwrap() {
        let p = e.unwrap().path();
        if p.extension().is_some_and(|x| x == "aratu") {
            out.push((
                p.display().to_string(),
                std::fs::read_to_string(&p).unwrap(),
            ));
        }
    }
    let mut pages = Vec::new();
    markdown(&root().join("book"), &mut pages);
    for p in pages {
        let md = std::fs::read_to_string(&p).unwrap();
        for (i, b) in blocks(&md).into_iter().enumerate() {
            out.push((format!("{} block {}", p.display(), i + 1), b));
        }
    }
    out
}

/// What a piece plays over 16 bars, without where it is written.
fn plays(src: &str) -> (Vec<String>, usize) {
    let c = compile(src);
    let errors = c.errors().count();
    let ev = render(&c.piece, &Options::default(), 0, 16)
        .events
        .iter()
        .map(|e| {
            format!(
                "{} {} {:.9} {:.9} {} {} {:?} {} {}",
                e.bar, e.beat, e.time, e.duration, e.part, e.line, e.kind, e.velocity, e.accent
            )
        })
        .collect();
    (ev, errors)
}

#[test]
fn every_piece_plays_the_same_in_every_language_and_comes_back() {
    let mut failures = Vec::new();
    let mut count = 0;
    for (place, src) in pieces() {
        count += 1;
        let before = plays(&src);
        for lang in [Lang::En, Lang::Pt, Lang::Es] {
            let shown = translate(&src, lang);
            let after = plays(&shown);
            if after != before {
                failures.push(format!("{place}: plays differently in {lang:?}:\n{shown}"));
                continue;
            }
            // There and back: from this language's text to the others and
            // back again gives it word for word.
            for other in [Lang::En, Lang::Pt, Lang::Es] {
                let back = translate(&translate(&shown, other), lang);
                if back != shown {
                    failures.push(format!(
                        "{place}: {lang:?} → {other:?} → {lang:?} changes the text:\n{shown}\n---\n{back}"
                    ));
                }
            }
        }
    }
    assert!(count > 300, "only {count} pieces");
    assert!(
        failures.is_empty(),
        "\n{}",
        failures[..failures.len().min(5)].join("\n\n")
    );
}

#[test]
fn a_piece_shown_in_one_language_is_not_mixed() {
    // Shown in one language, a piece's keywords are all of it (or of none,
    // like `tempo`, which Portuguese writes too).
    let mut mixed = Vec::new();
    for (place, src) in pieces() {
        for lang in [Lang::En, Lang::Pt, Lang::Es] {
            let n = languages(&translate(&src, lang));
            if n.mixed() {
                mixed.push(format!("{place} in {lang:?}: {n:?}"));
            }
        }
    }
    assert!(
        mixed.is_empty(),
        "\n{}",
        mixed[..mixed.len().min(10)].join("\n")
    );
}
