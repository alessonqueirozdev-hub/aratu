// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Alesson Lucas Oliveira de Queiroz. Terms: LICENSE and NOTICE.md.
//! Phase 2, first part (docs/DESIGN-NOTES.md, "Phase 2: functions and
//! counted loops"): motifs and patterns with parameters, motif moves in any
//! order, moves that read the music, and `every N beats`.

use aratu::compile;
use aratu::diag::{Lang, Message, Wanted};
use aratu::schedule::{EventKind, Options, render};

fn notes(src: &str, line: &str, bars: i64) -> Vec<(i64, u8)> {
    let c = compile(src);
    let problems: Vec<_> = c.diagnostics.iter().map(|d| d.text(Lang::Pt)).collect();
    assert!(problems.is_empty(), "{src}: {problems:?}");
    render(&c.piece, &Options::default(), 1, bars + 1)
        .events
        .iter()
        .filter(|e| e.line == line || e.line.ends_with(&format!(".{line}")))
        .filter_map(|e| match e.kind {
            EventKind::Note(n) => Some((e.bar, n)),
            _ => None,
        })
        .collect()
}

fn just(src: &str, line: &str, bars: i64) -> Vec<u8> {
    notes(src, line, bars).into_iter().map(|(_, n)| n).collect()
}

fn messages(src: &str) -> Vec<Message> {
    compile(src)
        .diagnostics
        .into_iter()
        .map(|d| d.message)
        .collect()
}

#[test]
fn a_motif_with_a_parameter() {
    let src = "tom: dó maior\nmotivo subida(n) = [n n+1 n+2 n+1]\nmelodia = | subida(dó4) subida(ré4) subida(mi4) subida(dó4) |";
    let written =
        "tom: dó maior\nmelodia = | [dó4 ré mi ré] [ré4 mi fá mi] [mi4 fá sol fá] [dó4 ré mi ré] |";
    assert_eq!(just(src, "melodia", 1), just(written, "melodia", 1));
}

#[test]
fn two_parameters_values_and_sums_as_arguments() {
    let src = "tom: dó maior\nseja raiz = dó4\nmotif par(nota, salto) = [nota nota+salto]\nm = | par(raiz, 2) par(raiz+1, 4) par(sol4, 2st) - |";
    // dó mi | ré lá | sol lá
    assert_eq!(just(src, "m", 1), [60, 64, 62, 69, 67, 69]);
    // In English and Spanish, the same.
    let en = "key: C major\nlet root = c4\nmotif pair(note, step) = [note note+step]\nm = | pair(root, 2) pair(root+1, 4) pair(g4, 2st) - |";
    assert_eq!(just(en, "m", 1), [60, 64, 62, 69, 67, 69]);
}

#[test]
fn an_argument_may_read_the_music() {
    // The round as an argument: the motif climbs a degree each time round.
    let src = "tom: dó maior\nmotif nota(n) = [n]\nm = | nota(dó4 + volta mod 4) _ _ _ |";
    assert_eq!(just(src, "m", 4), [62, 64, 65, 60]);
}

#[test]
fn calls_are_checked_in_musical_words() {
    let src = "motif subida(n) = [n n+1]\nm = | subida() _ _ _ |";
    assert!(
        messages(src).contains(&Message::ArityMismatch {
            name: "subida".into(),
            want: 1,
            got: 0
        }),
        "{:?}",
        messages(src)
    );
    let src = "motif subida(n) = [n n+1]\nm = | subida(dó4, 2) _ _ _ |";
    assert!(messages(src).contains(&Message::ArityMismatch {
        name: "subida".into(),
        want: 1,
        got: 2
    }));
    let src = "motif subida(n) = [n n+1]\nm = | subida(2 tempos) _ _ _ |";
    assert!(
        messages(src).iter().any(|m| matches!(
            m,
            Message::WrongKind {
                want: Wanted::Note,
                ..
            }
        )),
        "{:?}",
        messages(src)
    );
    for (src, name) in [
        ("motif subida(mi) = [mi4]", "mi"),
        ("motif subida(n, n) = [dó4]", "n"),
        ("motif subida(toque) = [dó4]", "toque"),
    ] {
        assert!(
            messages(src).contains(&Message::BadParam { name: name.into() }),
            "{src}: {:?}",
            messages(src)
        );
    }
    assert_eq!(
        Message::ArityMismatch {
            name: "subida".into(),
            want: 1,
            got: 0
        }
        .text(Lang::Pt),
        "`subida` leva 1 valor e recebeu nenhum valor: escreva `subida(…)`"
    );
}

#[test]
fn a_motif_may_not_call_itself() {
    let m = messages("motif ida = volta1\nmotif volta1 = ida\nm = | ida _ _ _ |");
    assert!(
        m.contains(&Message::MotifCycle {
            names: "ida → volta1 → ida".into()
        }),
        "{m:?}"
    );
    let m = messages("motif eco1 = [dó4 eco1]\nm = | eco1 _ _ _ |");
    assert!(
        m.contains(&Message::MotifCycle {
            names: "eco1 → eco1".into()
        }),
        "{m:?}"
    );
}

#[test]
fn a_pattern_with_a_parameter() {
    let virada = "pattern virada(alvo) { m = | alvo alvo+1 alvo+2 alvo+3 | }\n";
    let src = format!("tom: dó maior\n{virada}play virada(dó4), virada(sol4)");
    // Each call is a pattern of its own: one bar from dó, one from sol.
    assert_eq!(just(&src, "m", 2), [60, 62, 64, 65, 67, 69, 71, 72]);
    // Called before it is written, in `add` and in `every`.
    assert!(messages(&format!("add virada(dó4)\n{virada}")).is_empty());
    assert!(
        messages(&format!(
            "pattern g {{ hh = c c c c }}\nplay g\n{virada}every 4 bars: play virada(mi4)"
        ))
        .is_empty()
    );
    assert!(
        messages(&format!("{virada}play virada")).contains(&Message::ArityMismatch {
            name: "virada".into(),
            want: 1,
            got: 0
        })
    );
    assert!(
        messages("pattern g { hh = c c c c }\nplay g(1)").contains(&Message::ArityMismatch {
            name: "g".into(),
            want: 0,
            got: 1
        })
    );
    // Its arguments must be fixed: it is made once for them.
    assert!(matches!(
        messages(&format!("{virada}play virada(dó4 + volta)"))[..],
        [Message::FixedNeeded { .. }, ..]
    ));
    // A number as an argument, read by a verb inside the pattern.
    let v = "pattern forte(forca) { caixa = s s s s; caixa.velocity forca }\nplay forte(0.5)";
    assert!(messages(v).is_empty(), "{:?}", messages(v));
}

#[test]
fn moves_are_done_left_to_right() {
    let key = "tom: dó maior\nmotif riff = [mi4 ré dó]\n";
    // Two degrees up (sol fá mi), then inverted around sol: sol lá lá#.
    assert_eq!(
        just(&format!("{key}m = | riff+2.inv _ _ _ |"), "m", 1),
        [67, 69, 70]
    );
    // Inverted around mi (mi fá# sol#), then two degrees up: sol lá# si#.
    assert_eq!(
        just(&format!("{key}m = | riff.inv+2 _ _ _ |"), "m", 1),
        [67, 70, 72]
    );
    // Several moves in a row.
    assert_eq!(
        just(&format!("{key}m = | riff+1+1 _ _ _ |"), "m", 1),
        just(&format!("{key}m = | riff+2 _ _ _ |"), "m", 1)
    );
}

#[test]
fn a_move_may_read_the_music() {
    let src = "tom: dó maior\nmotif riff = [mi4 ré]\nm = | riff+volta _ _ _ |";
    // Round 1 one degree up, round 2 two…
    assert_eq!(just(src, "m", 3), [65, 64, 67, 65, 69, 67]);
    assert_eq!(
        messages("motif riff = [mi4 ré]\nm = | riff+volta.inv _ _ _ |"),
        [Message::LateShiftLast]
    );
}

#[test]
fn every_n_beats_starts_a_motion_again() {
    let src = "andamento: 120\npad = | lá3 _ _ _ |\nevery 2 beats: pad.lowpass.cutoff = 300 Hz -> 3000 Hz over 1 beat";
    let c = compile(src);
    assert!(c.diagnostics.is_empty(), "{:?}", c.diagnostics);
    let points: Vec<(i64, f64, f64)> = render(&c.piece, &Options::default(), 1, 3)
        .events
        .iter()
        .filter_map(|e| match &e.kind {
            EventKind::Param { id, value, .. } if id == "lowpass.cutoff" => {
                Some((e.bar, e.beat.to_f64(), *value))
            }
            _ => None,
        })
        .collect();
    // At each second beat it starts from 300 Hz again; a beat later it is
    // at 3000 Hz, and stays there until the next start.
    for (bar, beat) in [(1, 0.0), (1, 2.0), (2, 0.0), (2, 2.0)] {
        let at = points
            .iter()
            .rev()
            .find(|(b, x, _)| *b == bar && (*x - beat).abs() < 1e-9)
            .unwrap_or_else(|| panic!("no point at bar {bar} beat {beat}: {points:?}"));
        assert!((at.2 - 300.0).abs() < 1.0, "{at:?}");
    }
    let top = points
        .iter()
        .find(|(b, x, _)| *b == 1 && (*x - 1.5).abs() < 1e-9)
        .unwrap();
    assert!((top.2 - 3000.0).abs() < 1.0, "{top:?}");
    assert_eq!(
        messages(
            "pad = | lá3 _ _ _ |\nevery 2 beats: pad.lowpass.cutoff = 300 Hz -> 3000 Hz over 3 beats"
        ),
        [Message::EveryBeatsTooShort { beats: 2 }]
    );
}

#[test]
fn a_list_may_call_a_motif() {
    let src = "tom: dó maior\nmotif subida(n) = [n n+1 n+2 n+1]\nlist temas {\n  | subida(dó4) subida(sol4) _ _ |\n}\nm = temas.1";
    assert_eq!(just(src, "m", 1), [60, 62, 64, 62, 67, 69, 71, 69]);
}
