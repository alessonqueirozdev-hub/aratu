// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Alesson Lucas Oliveira de Queiroz. Terms: LICENSE and NOTICE.md.
//! `form: … once` (`uma vez`, `una vez`): the form plays through one time
//! and the piece ends; without it, the form starts again. And every example
//! whose form ends does so with every part heard and something sounding in
//! its last bar.

use aratu::compile;
use aratu::diag::Lang;
use aratu::schedule::{EventKind, Options, render};
use std::path::Path;

const SECTIONS: &str =
    "section a { bass = | a2 _ _ _ | e2 _ _ _ | }\nsection b { bass = | f2 _ c3 _ | }\n";

fn sounds(src: &str, from: i64, to: i64) -> Vec<i64> {
    let c = compile(src);
    let problems: Vec<_> = c.diagnostics.iter().map(|d| d.text(Lang::En)).collect();
    assert!(problems.is_empty(), "{src}: {problems:?}");
    render(&c.piece, &Options::default(), from, to)
        .events
        .iter()
        .filter(|e| !matches!(e.kind, EventKind::Param { .. }))
        .map(|e| e.bar)
        .collect()
}

#[test]
fn a_form_played_once_ends() {
    for once in ["once", "uma vez", "una vez"] {
        let src = format!("{SECTIONS}form: a b x2 {once}");
        let c = compile(&src);
        assert_eq!(c.piece.end(), Some(4), "{once}");
        let bars = sounds(&src, 1, 20);
        assert_eq!(bars.iter().max(), Some(&4), "{once}");
        assert!(sounds(&src, 5, 9).is_empty());
        let r = render(&c.piece, &Options::default(), 1, 20);
        assert_eq!(r.bars.len(), 4);
    }
    // Without it, the form starts again.
    let src = format!("{SECTIONS}form: a b x2");
    assert_eq!(compile(&src).piece.end(), None);
    assert_eq!(sounds(&src, 5, 6), [5]);
}

#[test]
fn every_example_that_ends_ends_well() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples");
    let mut ending = 0;
    for entry in std::fs::read_dir(&dir).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|e| e != "aratu") {
            continue;
        }
        let src = std::fs::read_to_string(&path).unwrap();
        let c = compile(&src);
        let Some(end) = c.piece.end() else {
            continue;
        };
        ending += 1;
        let r = render(&c.piece, &Options::default(), 0, end + 8);
        let name = path.display();
        assert_eq!(r.bars.last().map(|b| b.bar), Some(end), "{name}");
        let notes: Vec<_> = r
            .events
            .iter()
            .filter(|e| !matches!(e.kind, EventKind::Param { .. }))
            .collect();
        assert!(
            notes.iter().all(|e| e.bar <= end),
            "{name}: sound after the end"
        );
        assert!(
            notes.iter().any(|e| e.bar == end || e.bar == end - 1),
            "{name}: nothing sounds at the end"
        );
        // Every part written plays somewhere.
        for part in c.piece.all_parts() {
            assert!(
                notes.iter().any(|e| e.part == part.name),
                "{name}: {} never plays",
                part.name
            );
        }
        // The header says the form.
        assert!(
            src.contains("// Form:") || src.contains("// Forma:"),
            "{name}: no form in the header"
        );
    }
    assert!(ending >= 12, "{ending} examples end");
}
