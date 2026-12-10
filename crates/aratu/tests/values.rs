// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Alesson Lucas Oliveira de Queiroz. Terms: LICENSE and NOTICE.md.
//! Phase 1 toward a programming language (docs/DESIGN-NOTES.md): values
//! (`seja`, `sea`, `let`), expressions, the built-ins `compasso`, `volta` and
//! `tempo`, and the mistakes a student can make with them, each told.

use aratu::Ratio;
use aratu::ast::TimeUnit;
use aratu::compile;
use aratu::diag::{Lang, Message, Used, Wanted};
use aratu::expr::{Measure, Val};
use aratu::schedule::{EventKind, Options, render};

/// The notes of a line, bar by bar, over `bars` bars.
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

fn just_notes(src: &str, line: &str, bars: i64) -> Vec<u8> {
    notes(src, line, bars).into_iter().map(|(_, n)| n).collect()
}

fn messages(src: &str) -> Vec<Message> {
    compile(src)
        .diagnostics
        .into_iter()
        .map(|d| d.message)
        .collect()
}

fn first(src: &str) -> Message {
    let m = messages(src);
    assert!(!m.is_empty(), "{src} should be told");
    m[0].clone()
}

#[test]
fn a_value_for_the_bass_root() {
    let piece = |root: &str| {
        format!(
            "tom: lá menor\nandamento: 96\nseja raiz = {root}\nbaixo = | raiz _ raiz+4 _ | raiz+5 _ raiz+4 _ |"
        )
    };
    // lá2 _ mi3 _ | fá3 _ mi3 _
    assert_eq!(just_notes(&piece("lá2"), "baixo", 2), [45, 52, 53, 52]);
    // ré2 _ lá2 _ | si2 _ lá2 _
    assert_eq!(just_notes(&piece("ré2"), "baixo", 2), [38, 45, 47, 45]);
}

#[test]
fn the_same_piece_in_three_languages() {
    let pt = "tom: lá menor\nandamento: 96\nseja raiz = lá2\nbaixo = | raiz _ raiz+4 _ | raiz+5 _ raiz+4 _ |";
    let es = "tono: la menor\npulso: 96\nsea raíz = la2\nbaixo = | raíz _ raíz+4 _ | raíz+5 _ raíz+4 _ |";
    let en =
        "key: A minor\ntempo: 96\nlet root = a2\nbaixo = | root _ root+4 _ | root+5 _ root+4 _ |";
    let a = just_notes(pt, "baixo", 4);
    assert_eq!(a, just_notes(es, "baixo", 4));
    assert_eq!(a, just_notes(en, "baixo", 4));
}

#[test]
fn numbers_set_the_mix() {
    let src = "andamento: 110\nseja forca = 0.8\nbaixo = | dó2 _ sol1 _ |\npiano = | dó4+mi4+sol4 _ _ _ |\nbaixo.volume = forca - 0.1\npiano.volume = forca / 2";
    let c = compile(src);
    assert!(c.diagnostics.is_empty(), "{:?}", c.diagnostics);
    let volume = |part: &str| {
        c.piece
            .all_parts()
            .find(|p| p.name == part)
            .and_then(|p| p.params.iter().find(|s| s.id == "volume"))
            .map(|s| s.value)
            .unwrap()
    };
    assert!((volume("baixo") - 0.7).abs() < 1e-9);
    assert!((volume("piano") - 0.4).abs() < 1e-9);
    // The written number has a knob; the computed ones do not.
    assert_eq!(c.piece.values.len(), 1);
    assert_eq!(c.piece.values[0].name, "forca");
    assert_eq!(
        &src[c.piece.values[0].span.start..c.piece.values[0].span.end],
        "0.8"
    );
}

#[test]
fn durations_from_values() {
    let with = "andamento: 90\nseja passo = 1 colcheia\nmelodia = | mi4 sol lá _ |\nmelodia.eco passo * 3 x2";
    let written = "andamento: 90\nmelodia = | mi4 sol lá _ |\nmelodia.eco 3 colcheias x2";
    assert_eq!(notes(with, "melodia", 4), notes(written, "melodia", 4));
    let with = "seja passo = 1 colcheia\npad = | lá3 _ _ _ |\npad.lowpass.cutoff = 300 Hz -> 300 Hz * 8 em passo * 16";
    let c = compile(with);
    assert!(c.diagnostics.is_empty(), "{:?}", c.diagnostics);
    // `16ths` and fractions in every length.
    for src in [
        "m = | c4 d e f |\nm.echo 2 16ths",
        "bass = | c2 _ _ _ |\nbass.lowpass.cutoff = 300 Hz -> 4000 Hz over 4 16ths",
        "piano = | c4 d e f |\npiano: cresc to ff over (1/2) bar",
    ] {
        assert!(messages(src).is_empty(), "{src}: {:?}", messages(src));
    }
}

#[test]
fn volta_climbs_each_time_round() {
    let src = "tom: dó maior\nmotivo riff = [mi4 ré dó ré]\nseja degrau = volta mod 4\nmelodia = | riff riff riff degrau+1 | dó4 _ _ _ |";
    // The last beat of each round's first bar: a degree that climbs.
    let n = notes(src, "melodia", 10);
    let last: Vec<u8> = (0..5)
        .map(|r| {
            n.iter()
                .rev()
                .find(|(bar, _)| *bar == 2 * r + 1)
                .map(|(_, n)| *n)
                .unwrap()
        })
        .collect();
    // Rounds 1 to 5: 1 mod 4 + 1 = degree 2 (ré4), then 3, 4, 1, 2.
    assert_eq!(last, [62, 64, 65, 60, 62]);
}

#[test]
fn a_motif_moves_by_a_value() {
    let with = "tom: dó maior\nmotivo riff = [mi4 ré dó ré]\nseja passo = 2\nmelodia = | riff+passo riff riff riff |";
    let written =
        "tom: dó maior\nmotivo riff = [mi4 ré dó ré]\nmelodia = | riff+2 riff riff riff |";
    assert_eq!(notes(with, "melodia", 2), notes(written, "melodia", 2));
}

#[test]
fn volta_counts_the_rounds_of_a_line_from_one() {
    // A line of two bars is in round 1 in bars 1 and 2, round 2 in 3 and 4.
    let src = "seja alvo = dó4 + volta mod 4\nm = | alvo _ _ _ | - |";
    assert_eq!(notes(src, "m", 6), [(1, 62), (3, 64), (5, 65)]);
    // In a section, `verso x2` is two rounds of the section, and the form
    // starting over goes on counting: rounds 1, 2, 3, 4.
    let src = "seja alvo = dó4 + volta mod 4\nsection verso { m = | alvo _ _ _ | }\nform: verso x2";
    assert_eq!(just_notes(src, "m", 4), [62, 64, 65, 60]);
}

#[test]
fn compasso_steps_a_filter_at_each_bar_line() {
    let src = "andamento: 124\nbaixo = | dó2 dó2 dó3 dó2 |\nbaixo.lowpass.cutoff = 200 Hz * (compasso mod 4 + 1)";
    let c = compile(src);
    assert!(c.diagnostics.is_empty(), "{:?}", c.diagnostics);
    let cutoffs: Vec<(i64, f64)> = render(&c.piece, &Options::default(), 1, 7)
        .events
        .iter()
        .filter_map(|e| match &e.kind {
            EventKind::Param { id, value, .. } if id == "lowpass.cutoff" => Some((e.bar, *value)),
            _ => None,
        })
        .collect();
    assert_eq!(
        cutoffs,
        [
            (1, 400.0),
            (2, 600.0),
            (3, 800.0),
            (4, 200.0),
            (5, 400.0),
            (6, 600.0)
        ]
    );
}

#[test]
fn tempo_is_the_beat_where_the_note_falls() {
    let src = "seja escada = dó4 + tempo - 1\nm = | escada escada escada escada |";
    assert_eq!(just_notes(src, "m", 1), [60, 62, 64, 65]);
}

#[test]
fn constant_values_in_times() {
    let with = "andamento: 120\nseja refrão_começa = 9\npattern verso { hh = c c c c }\npattern refrão { hh = o o o o }\nplay verso\nno compasso refrão_começa: toque refrão";
    let written = "andamento: 120\npattern verso { hh = c c c c }\npattern refrão { hh = o o o o }\nplay verso\nno compasso 9: toque refrão";
    let ev = |src: &str| {
        let c = compile(src);
        assert!(c.diagnostics.is_empty(), "{:?}", c.diagnostics);
        render(&c.piece, &Options::default(), 1, 12)
            .events
            .iter()
            .map(|e| format!("{} {} {:?}", e.bar, e.beat, e.kind))
            .collect::<Vec<_>>()
    };
    assert_eq!(ev(with), ev(written));
    assert!(messages("m = | c4 d e f |\nevery 2 * 2 bars: m.transpose +1 st").is_empty());
}

#[test]
fn moving_notes_one_rule() {
    // `+n` is degrees, `+n st` semitones; `.transpose` counts semitones but
    // asks for the unit, and takes degrees when told.
    let m = messages("m = | c4 d e f |\nm.transpose +2");
    assert_eq!(m, [Message::TransposeUnit { steps: 2 }]);
    assert_eq!(
        just_notes("m = | c4 d e f |\nm.transpose +2 st", "m", 1),
        [62, 64, 66, 67]
    );
    assert_eq!(
        just_notes(
            "tom: dó maior\nm = | c4 d e f |\nm.transpose +2 graus",
            "m",
            1
        ),
        [64, 65, 67, 69]
    );
    assert_eq!(
        Message::TransposeUnit { steps: -12 }.text(Lang::Pt),
        "`.transpose -12` move 12 semitons; escreva `-12 st` para deixar claro (sem `st`, `-12` são graus)"
    );
}

#[test]
fn repeat_counts_everywhere() {
    for src in [
        "pattern a { hh = c c c c }\npattern b { sd = s s s s }\nplay a ×3, b",
        "section a { hh = c c c c }\nform: a ×2",
        "m = | [e4 d c d]×4 |",
    ] {
        assert!(messages(src).is_empty(), "{src}: {:?}", messages(src));
    }
    assert_eq!(
        first("m = | [e4 d c d] x4 |"),
        Message::SpacedRepeat {
            text: "[e4 d c d] x4".into()
        }
    );
    assert!(matches!(
        first("hh = [cc] x4"),
        Message::SpacedRepeat { .. }
    ));
    // Bars of rest keep their spaced count.
    assert!(messages("m = | c4 d e f | - x8 |").is_empty());
}

#[test]
fn each_new_mistake_is_told() {
    let cases: Vec<(&str, Message)> = vec![
        ("seja\nm = | c4 _ _ _ |", Message::LetNoName),
        (
            "seja raiz lá2",
            Message::LetNoEquals {
                name: "raiz".into(),
            },
        ),
        (
            "seja raiz =",
            Message::LetEmpty {
                name: "raiz".into(),
            },
        ),
        ("seja mi = 3", Message::ValueLikeANote { name: "mi".into() }),
        (
            "seja toque = 3",
            Message::ValueLikeAKeyword {
                name: "toque".into(),
            },
        ),
        (
            "baixo = | c2 _ _ _ |\nseja baixo = 3",
            Message::ValueNameUsed {
                name: "baixo".into(),
                by: Used::Line,
            },
        ),
        (
            "seja raiz = 1\nseja raiz = 2",
            Message::ValueTwice {
                name: "raiz".into(),
            },
        ),
        (
            "seja um = dois + 1\nseja dois = um",
            Message::ValueCycle {
                names: "dois → um → dois".into(),
            },
        ),
        (
            "seja raiz = lá",
            Message::NoteWithoutOctave { note: "lá".into() },
        ),
        ("seja x = dó4 * 2", Message::NoteTimes),
        ("seja x = dó4 + mi4", Message::NotesAdded),
        ("seja x = dó4 + 1.5", Message::NoteFraction),
        (
            "seja x = 1 tempo + 2",
            Message::MissingUnit {
                with: Val::Duration(Ratio::int(1), TimeUnit::Beats),
            },
        ),
        (
            "seja x = 300 Hz + 20 ms",
            Message::UnitsDiffer {
                left: Val::Quantity(Ratio::int(300), Measure::Hz),
                right: Val::Quantity(Ratio::int(20), Measure::Ms),
            },
        ),
        ("seja x = 3 / 0", Message::DivideByZero),
        ("seja x = 3 mod 0", Message::BadMod),
        ("seja x = seção", Message::SectionNotYet),
        ("no compasso 9: seja x = 3", Message::LetWithTime),
        (
            "seja baixo.volume = 1",
            Message::LetDotted {
                path: "baixo.volume".into(),
            },
        ),
        (
            "seja raiz = lá2\nmelodia = raiz",
            Message::LineFromValue {
                line: "melodia".into(),
                value: "raiz".into(),
            },
        ),
        (
            "seja raiz = lá2\ntoque raiz",
            Message::PlayValue {
                name: "raiz".into(),
            },
        ),
        (
            "baixo = | c2 _ _ _ |\nseja x = baixo.volume * 2",
            Message::ParamInExpression {
                path: "baixo.volume".into(),
            },
        ),
        (
            "x = 3\nm = | c4 _ _ _ |\nm.velocity x",
            Message::ParamNotValue { name: "x".into() },
        ),
        (
            "seja raiz = lá2\nm = | raix _ _ _ |",
            Message::UnknownNote {
                text: "raix".into(),
            },
        ),
        (
            "seja raiz = 2\nm = | c4 _ _ _ |\nm.velocity raix",
            Message::UnknownValue {
                name: "raix".into(),
                closest: Some("raiz".into()),
            },
        ),
        (
            "m = | c4 _ _ _ |\nno compasso volta: m.transpose +1 st",
            Message::FixedNeeded {
                builtin: "volta".into(),
            },
        ),
        (
            "andamento: 100 + compasso",
            Message::FixedNeeded {
                builtin: "compasso".into(),
            },
        ),
        (
            "baixo = | c2 _ _ _ |\nbaixo.volume = volta / 4",
            Message::LoopWithoutRound,
        ),
        (
            "baixo = | c2 _ _ _ |\nbaixo.volume = tempo / 4",
            Message::BeatOutsideBar,
        ),
        (
            "seja raiz = 2 tempos\nm = | raiz _ _ _ |",
            Message::WrongKind {
                want: Wanted::Note,
                got: Some(Val::Duration(Ratio::int(2), TimeUnit::Beats)),
            },
        ),
        (
            "m = | c4 _ _ _ |\nm.rotate 3/2",
            Message::NotWhole {
                verb: "rotate".into(),
                value: 1.5,
            },
        ),
    ];
    for (src, want) in cases {
        let m = messages(src);
        assert!(m.contains(&want), "{src}\n  want {want:?}\n  got {m:?}");
        // Every message has its words in the three languages.
        for lang in [Lang::Pt, Lang::Es, Lang::En] {
            assert!(!want.text(lang).is_empty());
        }
    }
}

#[test]
fn a_note_off_the_keyboard_is_told_before_it_plays() {
    let m = messages("seja alto = sol9 + volta\nm = | alto _ _ _ |");
    assert!(m.contains(&Message::NoteOffKeyboard { bar: 1 }), "{m:?}");
}

#[test]
fn values_in_a_block_stay_in_it() {
    let src = "pattern a {\n  seja alvo = dó4\n  m = | alvo _ _ _ |\n}\nplay a";
    assert!(messages(src).is_empty(), "{:?}", messages(src));
    let outside =
        "pattern a {\n  seja alvo = dó4\n  m = | alvo _ _ _ |\n}\nplay a\nn = | alvo _ _ _ |";
    // Outside the block, `alvo` is read as notes again, and is none.
    assert!(
        messages(outside)
            .iter()
            .any(|m| matches!(m, Message::UnknownNote { .. })),
        "{:?}",
        messages(outside)
    );
}

#[test]
fn names_that_are_lines_today_stay_lines() {
    // `seja = | … |` is a line called `seja`, as before.
    assert_eq!(
        just_notes("seja = | c4 d e f |", "seja", 1),
        [60, 62, 64, 65]
    );
    // `x = 3` stays a number for every part.
    assert!(matches!(
        messages("x = 3")[..],
        [Message::UnknownParam { .. }]
    ));
}
