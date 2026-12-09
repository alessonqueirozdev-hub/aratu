// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Alesson Lucas Oliveira de Queiroz. Terms: LICENSE and NOTICE.md.
//! What writing the grammar down (9 December 2026, docs/GRAMMAR.md) found:
//! chance that moved with the text around it, and things accepted in
//! silence that played something else.

use aratu::compile;
use aratu::diag::{Defined, Lang, Message};
use aratu::schedule::{Options, render};

/// What a line plays over sixteen bars, without where it is written.
fn plays(src: &str, line: &str) -> Vec<String> {
    let c = compile(src);
    let errors: Vec<_> = c.errors().map(|d| d.text(Lang::En)).collect();
    assert!(errors.is_empty(), "{src}: {errors:?}");
    render(&c.piece, &Options::default(), 1, 17)
        .events
        .iter()
        .filter(|e| e.line == line || e.line.ends_with(&format!(".{line}")))
        .map(|e| {
            format!(
                "{} {} {:.6} {:?} {}",
                e.bar, e.beat, e.duration, e.kind, e.velocity
            )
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

const HH: &str = "hh = c? c?30% {c|o} c? | {cc|co|oc} c?70% c? [c? c?] |";

#[test]
fn chance_does_not_move_with_the_text_around_it() {
    let alone = plays(&format!("seed 7\n{HH}"), "hh");
    assert!(!alone.is_empty());
    let same = [
        // A comment above.
        format!("seed 7\n// the hats improvise\n{HH}"),
        // Another line above, and that line changed.
        format!("seed 7\nbaixo = | c2 _ _ _ |\n{HH}"),
        format!("seed 7\nbaixo = | c2 _ g1 _ | f1 _ _ _ |\n{HH}"),
        // Spaces inside the line and around it.
        format!("seed 7\n   {}", HH.replace(' ', "  ")),
        // The seed written after the line.
        format!("{HH}\nseed 7"),
    ];
    for src in &same {
        assert_eq!(plays(src, "hh"), alone, "{src}");
    }
    // Another seed is another improvisation.
    assert_ne!(plays(&format!("seed 8\n{HH}"), "hh"), alone);
}

#[test]
fn every_hit_draws_its_own_chance() {
    // Four places in a bar, each drawn apart: over sixteen bars they do not
    // all keep or all drop together.
    let hits = plays("seed 3\nhh = c? c? c? c?", "hh");
    let per_bar: Vec<usize> = (1..=16)
        .map(|b| {
            hits.iter()
                .filter(|e| e.starts_with(&format!("{b} ")))
                .count()
        })
        .collect();
    assert!(per_bar.iter().any(|n| (1..4).contains(n)), "{per_bar:?}");
}

#[test]
fn a_pattern_or_section_written_twice_is_told() {
    let m = messages("pattern a { hh = c c c c }\npattern a { sd = s s s s }\nplay a");
    assert!(
        m.contains(&Message::DuplicateGroup {
            name: "a".into(),
            section: false
        }),
        "{m:?}"
    );
    let m = messages("section v { hh = c c c c }\nsection v { sd = s s s s }\nform: v");
    assert!(
        m.contains(&Message::DuplicateGroup {
            name: "v".into(),
            section: true
        }),
        "{m:?}"
    );
    // A pattern and a section may share a name.
    assert!(
        messages("pattern v { hh = c c c c }\nsection v { sd = s s s s }\nplay v\nform: v")
            .is_empty()
    );
}

#[test]
fn a_definition_may_not_hide_a_note() {
    for (src, name, what) in [
        ("motif e = [c4 d]\nm = | c4 e f g |", "e", Defined::Motif),
        (
            "motivo sol = [c4 d]\nm = | c4 sol f g |",
            "sol",
            Defined::Motif,
        ),
        (
            "motif dó4 = [c4 d]\nm = | dó4 d e f |",
            "dó4",
            Defined::Motif,
        ),
        (
            "row sib = 0 1 2\nm = | o o o o | from sib",
            "sib",
            Defined::Row,
        ),
        ("list la {\n | c4 d e f |\n}\nm = la.1", "la", Defined::List),
    ] {
        let m = messages(src);
        assert!(
            m.contains(&Message::DefinitionLikeANote {
                name: name.into(),
                what
            }),
            "{src}: {m:?}"
        );
    }
    // Names that only start like a note are fine.
    for src in [
        "motif eco = [c4 d]\nm = | eco eco eco eco |",
        "motif solo = [c4 d]\nm = | solo solo solo solo |",
        "motif bass = [c4 d]\nm = | bass bass bass bass |",
    ] {
        assert!(messages(src).is_empty(), "{src}: {:?}", messages(src));
    }
}

const PATTERNS: &str = "pattern groove { hh = c c c c }\npattern fill { sd = s s s s }\npattern crash { cr = x - - - }\nplay groove\n";

/// Which pattern plays in each of bars 1 to 8.
fn which(src: &str) -> Vec<&'static str> {
    let c = compile(src);
    assert!(!c.has_errors(), "{:?}", c.diagnostics);
    let events = render(&c.piece, &Options::default(), 1, 9).events;
    (1..=8)
        .map(|b| {
            let lines: Vec<&str> = events
                .iter()
                .filter(|e| e.bar == b)
                .map(|e| e.line.as_str())
                .collect();
            if lines.iter().any(|l| l.ends_with("cr")) {
                "crash"
            } else if lines.iter().any(|l| l.ends_with("sd")) {
                "fill"
            } else {
                "groove"
            }
        })
        .collect()
}

#[test]
fn every_plays_the_whole_phrase() {
    assert_eq!(
        which(&format!("{PATTERNS}every 4 bars: play fill x2")),
        [
            "groove", "groove", "fill", "fill", "groove", "groove", "fill", "fill"
        ]
    );
    assert_eq!(
        which(&format!("{PATTERNS}every 4 bars: play fill, crash")),
        [
            "groove", "groove", "fill", "crash", "groove", "groove", "fill", "crash"
        ]
    );
    assert_eq!(
        which(&format!("{PATTERNS}every 4 bars, first: play fill, crash")),
        [
            "fill", "crash", "groove", "groove", "fill", "crash", "groove", "groove"
        ]
    );
    // One pattern, as before.
    assert_eq!(
        which(&format!("{PATTERNS}every 4 bars: play fill")),
        [
            "groove", "groove", "groove", "fill", "groove", "groove", "groove", "fill"
        ]
    );
    for once in [
        "every 4 bars: play fill once",
        "a cada 4 compassos: adicione crash uma vez",
    ] {
        assert!(messages(&format!("{PATTERNS}{once}")).contains(&Message::EveryOnce));
    }
}

const TEMAS: &str = "list temas {\n | e4 d c d | e e e _ |\n | d4 d d _ |\n}\n";

#[test]
fn a_list_drawn_at_random_takes_the_whole_line() {
    assert_eq!(
        plays(&format!("{TEMAS}seed 5\nm = | temas.random |"), "m"),
        plays(&format!("{TEMAS}seed 5\nm = temas.random"), "m")
    );
    let m = messages(&format!("{TEMAS}m = | temas.random | temas.2 |"));
    let told = Message::ListMelodyInBeat {
        name: "temas".into(),
        pick: "random".into(),
        random: true,
    };
    assert!(m.contains(&told), "{m:?}");
    // The message no longer offers what it refuses.
    assert!(!told.text(Lang::Pt).contains("ou `.random`"));
    let m = messages(&format!("{TEMAS}m = | temas.all c4 |"));
    assert!(
        m.iter()
            .any(|m| matches!(m, Message::ListMelodyInBeat { random: false, .. })),
        "{m:?}"
    );
}

#[test]
fn numbers_are_not_cut_or_misread_in_silence() {
    let m = messages("m = | c4 d e f |\nm.transpose -1.5");
    assert!(
        m.contains(&Message::NotWhole {
            verb: "transpose".into(),
            value: -1.5
        }),
        "{m:?}"
    );
    let m = messages("hh = cc co cc cc\nhh.rotate 1.5");
    assert!(
        m.contains(&Message::NotWhole {
            verb: "rotate".into(),
            value: 1.5
        }),
        "{m:?}"
    );
    let m = messages("hh = cc cc cc cc\nhh.density 0.5");
    assert!(
        m.contains(&Message::DensityFraction { value: 0.5 }),
        "{m:?}"
    );
    for fine in [
        "hh = cc cc cc cc\nhh.density 50",
        "hh = cc cc cc cc\nhh.density 50%",
        "hh = cc cc cc cc\nhh.density 0.5%",
        "hh = cc cc cc cc\nhh.rotate -1",
        "m = | c4 d e f |\nm.transpose -1 st",
        "m = | c4 d e f |\nm.transpose +3st",
    ] {
        assert!(messages(fine).is_empty(), "{fine}: {:?}", messages(fine));
    }
    assert_eq!(
        Message::NotWhole {
            verb: "rotate".into(),
            value: 1.5
        }
        .text(Lang::Pt),
        "`rotate` anda em passos inteiros, e `1,5` não é inteiro: escreva `rotate 1` ou `rotate 2`"
    );
}

#[test]
fn levada_is_only_the_ready_made_groove() {
    // `levada samba` is the groove; a line called `levada` is told, with the
    // word for a line of strums.
    assert!(messages("levada samba").is_empty());
    assert_eq!(
        messages("violão { chords = | Am | F |; levada = d u d u }")[..],
        [Message::LevadaLine]
    );
    assert!(Message::LevadaLine.text(Lang::Pt).contains("batida = d u"));
    assert!(messages("violão { chords = | Am | F |; batida = d u d u }").is_empty());
}
