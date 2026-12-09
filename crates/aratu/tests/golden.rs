// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Alesson Lucas Oliveira de Queiroz. Terms: LICENSE and NOTICE.md.
//! Every example piece and every Aratu block of the book plays, bit for
//! bit, the events recorded in `tests/golden.txt`.
//!
//! A piece is known by a digest of its text, so moving a block in the book
//! keeps its record, and a block whose text changes is a new piece, with no
//! record yet. The record of each piece is a digest of its events over bars
//! 0 to 64, written out exactly (beats as fractions). A change of the
//! language that changes what a piece plays fails here and names the piece.
//!
//! `ARATU_GOLDEN=write cargo test -p aratu --test golden` writes the record
//! again; it is done only by a change that means to change events, and the
//! pull request says which pieces changed and why.

use aratu::compile;
use aratu::schedule::{Options, render};
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

const BARS: i64 = 64;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn fnv(text: &str) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in text.bytes() {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    h
}

/// Every Aratu block of a Markdown page, answers too.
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

fn markdown_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for e in entries {
        let p = e.unwrap().path();
        if p.is_dir() {
            markdown_files(&p, out);
        } else if p.extension().is_some_and(|x| x == "md") {
            out.push(p);
        }
    }
}

/// Every piece: (where it is, its text).
fn pieces() -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut examples: Vec<PathBuf> = std::fs::read_dir(root().join("examples"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|x| x == "aratu"))
        .collect();
    examples.sort();
    for p in examples {
        let name = format!("examples/{}", p.file_name().unwrap().to_string_lossy());
        out.push((name, std::fs::read_to_string(p).unwrap()));
    }
    let mut pages = Vec::new();
    markdown_files(&root().join("book"), &mut pages);
    pages.sort();
    for p in pages {
        let md = std::fs::read_to_string(&p).unwrap();
        let rel = p
            .strip_prefix(root())
            .unwrap()
            .to_string_lossy()
            .to_string();
        for (i, b) in blocks(&md).into_iter().enumerate() {
            out.push((format!("{rel} block {}", i + 1), b));
        }
    }
    out
}

/// The events of bars 0 to 64, written out exactly.
fn events(src: &str) -> String {
    let c = compile(src);
    let r = render(&c.piece, &Options::default(), 0, BARS);
    let mut s = String::new();
    for e in &r.events {
        writeln!(
            s,
            "{} {} {:.9} {:.9} {} {} {:?} {} {} {}-{} {:?} {}",
            e.bar,
            e.beat,
            e.time,
            e.duration,
            e.part,
            e.line,
            e.kind,
            e.velocity,
            e.accent,
            e.span.start,
            e.span.end,
            e.also,
            e.grace
        )
        .unwrap();
    }
    s
}

#[test]
fn every_piece_plays_as_recorded() {
    let path = root().join("crates/aratu/tests/golden.txt");
    // The same text in several places (the three languages share some) is
    // one piece, known by all its places.
    let mut now: BTreeMap<u64, (u64, Vec<String>)> = BTreeMap::new();
    for (place, src) in pieces() {
        now.entry(fnv(&src))
            .or_insert_with(|| (fnv(&events(&src)), Vec::new()))
            .1
            .push(place);
    }
    if std::env::var("ARATU_GOLDEN").is_ok_and(|v| v == "write") {
        let mut text = String::from(
            "# The digest of each piece's text, of its events over bars 0 to 64, and where it is.\n",
        );
        for (piece, (ev, places)) in &now {
            writeln!(text, "{piece:016x} {ev:016x} {}", places.join(", ")).unwrap();
        }
        std::fs::write(&path, text).unwrap();
        return;
    }
    let recorded = std::fs::read_to_string(&path).unwrap();
    let mut changed = Vec::new();
    let mut compared = 0;
    for line in recorded.lines().filter(|l| !l.starts_with('#')) {
        let mut w = line.splitn(3, ' ');
        let (Some(piece), Some(ev)) = (w.next(), w.next()) else {
            continue;
        };
        let piece = u64::from_str_radix(piece, 16).unwrap();
        let ev = u64::from_str_radix(ev, 16).unwrap();
        if let Some((now_ev, places)) = now.get(&piece) {
            compared += 1;
            if *now_ev != ev {
                changed.extend(places.iter().cloned());
            }
        }
    }
    assert!(compared > 100, "only {compared} pieces compared");
    assert!(
        changed.is_empty(),
        "these pieces play differently from the record:\n{}",
        changed.join("\n")
    );
}
