// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Alesson Lucas Oliveira de Queiroz. Terms: LICENSE and NOTICE.md.
//! Phase 2, second part: counted loops, in a bar and as statements, in the
//! three languages, always bounded.

use aratu::compile;
use aratu::diag::{Lang, Message};
use aratu::schedule::{EventKind, Options, render};

fn events(src: &str, bars: i64) -> Vec<String> {
    let c = compile(src);
    let problems: Vec<_> = c.diagnostics.iter().map(|d| d.text(Lang::Pt)).collect();
    assert!(problems.is_empty(), "{src}: {problems:?}");
    render(&c.piece, &Options::default(), 1, bars + 1)
        .events
        .iter()
        .map(|e| format!("{} {} {:?} {}", e.bar, e.beat, e.kind, e.velocity))
        .collect()
}

fn just(src: &str, bars: i64) -> Vec<u8> {
    let c = compile(src);
    let problems: Vec<_> = c.diagnostics.iter().map(|d| d.text(Lang::Pt)).collect();
    assert!(problems.is_empty(), "{src}: {problems:?}");
    render(&c.piece, &Options::default(), 1, bars + 1)
        .events
        .iter()
        .filter_map(|e| match e.kind {
            EventKind::Note(n) => Some(n),
            _ => None,
        })
        .collect()
}

fn messages(src: &str) -> Vec<Message> {
    compile(src)
        .diagnostics
        .into_iter()
        .map(|d| d.message)
        .collect()
}

#[test]
fn a_loop_writes_beats_in_a_bar() {
    let looped = "tom: dó maior\nm = | para i de 0 a 3: dó4+i |";
    let written = "tom: dó maior\nm = | dó4 ré4 mi4 fá4 |";
    assert_eq!(events(looped, 2), events(written, 2));
    // After other beats, and down as well as up.
    assert_eq!(
        just("tom: dó maior\nm = | sol4 para i de 3 a 1: dó4+i |", 1),
        [67, 65, 64, 62]
    );
    // Several beats a round, and a motif called with the loop's name.
    assert_eq!(
        just(
            "tom: dó maior\nmotif nota(n) = [n]\nm = | para i de 0 a 1: nota(dó4+i) - |",
            1
        ),
        [60, 62]
    );
}

#[test]
fn a_loop_over_a_list() {
    let pt = "m = | para cada nota em [dó4 mi4 sol4 dó5]: nota |";
    let es = "m = | para cada nota en [do4 mi4 sol4 do5]: nota |";
    let en = "m = | for each note in [c4 e4 g4 c5]: note |";
    assert_eq!(just(pt, 1), [60, 64, 67, 72]);
    assert_eq!(just(es, 1), [60, 64, 67, 72]);
    assert_eq!(just(en, 1), [60, 64, 67, 72]);
}

#[test]
fn a_loop_writes_statements() {
    let looped = "pattern g { hh = c c c c }\npattern f { sd = s s s s }\nplay g\npara i de 1 a 3: no compasso i * 4: toque f uma vez";
    let written = "pattern g { hh = c c c c }\npattern f { sd = s s s s }\nplay g\nat bar 4: play f once\nat bar 8: play f once\nat bar 12: play f once";
    assert_eq!(events(looped, 13), events(written, 13));
    // A block, in English and Spanish.
    let block = "pattern g { hh = c c c c }\npattern f { sd = s s s s }\nplay g\nfor i in 1 to 3 {\n  at bar i * 4: play f once\n}";
    assert_eq!(events(block, 13), events(written, 13));
    let es = "pattern g { hh = c c c c }\npattern f { sd = s s s s }\nplay g\npara i de 1 a 3 {\n  en el compás i * 4: toca f una vez\n}";
    assert_eq!(events(es, 13), events(written, 13));
}

#[test]
fn a_loop_calls_a_pattern_with_its_name() {
    let src = "tom: dó maior\npattern subida(alvo) { m = | alvo alvo+1 alvo+2 alvo+3 | }\npara i de 0 a 2: no compasso i + 1: toque subida(dó4 + i) uma vez";
    assert_eq!(
        just(src, 3),
        [60, 62, 64, 65, 62, 64, 65, 67, 64, 65, 67, 69]
    );
}

#[test]
fn bounds_may_be_values_but_not_the_music() {
    let src = "seja voltas = 3\nm = | para i de 1 a voltas + 1: dó4 |";
    assert_eq!(just(src, 1), [60, 60, 60, 60]);
    let m = messages("m = | para i de 1 a volta: dó4 |");
    assert!(
        m.iter().any(|m| matches!(m, Message::FixedNeeded { .. })),
        "{m:?}"
    );
}

#[test]
fn every_loop_is_bounded() {
    assert!(
        messages("m = | para i de 1 a 100: dó4 |").contains(&Message::LoopTooLong { most: 64 })
    );
    assert!(
        messages("para i de 1 a 1000: no compasso i: tempo 120")
            .contains(&Message::LoopTooLong { most: 256 })
    );
    // Many loops together are told too.
    let many = (0..5)
        .map(|k| format!("para i{k} de 1 a 250: no compasso i{k}: tempo 120"))
        .collect::<Vec<_>>()
        .join("\n");
    assert!(messages(&many).contains(&Message::LoopsTooLong { most: 1024 }));
}

#[test]
fn loop_mistakes_are_told() {
    assert!(messages("m = | para i de 1 3: dó4 |").contains(&Message::LoopShape));
    assert!(messages("para i de 1 a 2:").contains(&Message::LoopEmpty));
    assert!(messages("para i de 1 a 2 {\n  seja x = i\n}").contains(&Message::LetInLoop));
    assert!(
        messages("m = | para mi de 1 a 2: dó4 |")
            .contains(&Message::BadParam { name: "mi".into() })
    );
    // Lines and parts called `para` keep their meaning.
    assert_eq!(just("para = | dó4 _ _ _ |", 1), [60]);
    assert!(messages("para = | dó4 _ _ _ |\npara: fora").is_empty());
}
