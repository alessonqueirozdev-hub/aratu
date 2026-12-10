// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Alesson Lucas Oliveira de Queiroz. Terms: LICENSE and NOTICE.md.
//! Phase 3: conditions (`se`, `si`, `if`), `senão`, comparisons, `e`, `ou`,
//! `não`, `par`, `acaso`, `seção`, and `a cada` as a shortcut for a
//! condition on the bar.

use aratu::Ratio;
use aratu::compile;
use aratu::diag::{Lang, Message};
use aratu::expr::Val;
use aratu::schedule::{EventKind, Options, render};

fn events(src: &str, bars: i64) -> Vec<String> {
    let c = compile(src);
    let problems: Vec<_> = c.diagnostics.iter().map(|d| d.text(Lang::Pt)).collect();
    assert!(problems.is_empty(), "{src}: {problems:?}");
    render(&c.piece, &Options::default(), 1, bars + 1)
        .events
        .iter()
        .map(|e| {
            format!(
                "{} {} {:?} {} {}",
                e.bar, e.beat, e.kind, e.velocity, e.part
            )
        })
        .collect()
}

fn notes(src: &str, bars: i64) -> Vec<(i64, u8)> {
    let c = compile(src);
    let problems: Vec<_> = c.diagnostics.iter().map(|d| d.text(Lang::Pt)).collect();
    assert!(problems.is_empty(), "{src}: {problems:?}");
    render(&c.piece, &Options::default(), 1, bars + 1)
        .events
        .iter()
        .filter_map(|e| match e.kind {
            EventKind::Note(n) => Some((e.bar, n)),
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

const GROOVE: &str = "pattern base { hh = c c c c }\npattern fill { sd = s s s s }\npattern crash { cr = x - - - }\nplay base\n";

#[test]
fn every_is_a_shortcut_for_a_condition_on_the_bar() {
    for (every, cond) in [
        (
            "every 4 bars: play fill",
            "se compasso mod 4 == 0: toque fill",
        ),
        (
            "a cada 4 compassos: toque fill",
            "if bar mod 4 == 0: play fill",
        ),
        (
            "every 4 bars, first: add crash",
            "se compasso mod 4 == 1: adicione crash",
        ),
        (
            "every 3 bars: add crash",
            "si compás mod 3 == 0: añade crash",
        ),
    ] {
        assert_eq!(
            events(&format!("{GROOVE}{every}"), 12),
            events(&format!("{GROOVE}{cond}"), 12),
            "{every} / {cond}"
        );
    }
    let bass = "bass = | c2 _ _ _ |\n";
    assert_eq!(
        events(&format!("{bass}every 2 bars: bass: out"), 8),
        events(&format!("{bass}se compasso mod 2 == 0: bass: out"), 8)
    );
}

#[test]
fn else_takes_the_other_bars() {
    let src = format!("{GROOVE}se par(compasso): toque fill senão: toque crash");
    let ev = events(&src, 4);
    let parts: Vec<&str> = ev.iter().map(|e| e.rsplit(' ').next().unwrap()).collect();
    assert!(
        ev.iter()
            .filter(|e| e.starts_with("1 "))
            .all(|e| e.contains("Crash")),
        "{ev:?}"
    );
    assert!(
        ev.iter()
            .filter(|e| e.starts_with("2 "))
            .all(|e| e.contains("Snare")),
        "{ev:?}"
    );
    assert!(!parts.is_empty());
    // A block, and `} senão {` on one line.
    let block =
        format!("{GROOVE}se par(compasso) {{\n  toque fill\n}} senão {{\n  toque crash\n}}");
    assert_eq!(events(&block, 4), ev);
    let blocks =
        format!("{GROOVE}se par(compasso) {{\n  toque fill\n}}\nsenão {{\n  toque crash\n}}");
    assert_eq!(events(&blocks, 4), ev);
}

#[test]
fn and_or_not_and_comparisons() {
    let pick = |cond: &str| -> Vec<i64> {
        let src = format!("{GROOVE}se {cond}: adicione crash");
        let c = compile(&src);
        assert!(c.diagnostics.is_empty(), "{cond}: {:?}", c.diagnostics);
        let ev = render(&c.piece, &Options::default(), 1, 9).events;
        let mut bars: Vec<i64> = ev
            .iter()
            .filter(|e| format!("{:?}", e.kind).contains("Crash"))
            .map(|e| e.bar)
            .collect();
        bars.dedup();
        bars
    };
    assert_eq!(pick("compasso > 6"), [7, 8]);
    assert_eq!(pick("compasso <= 2"), [1, 2]);
    assert_eq!(pick("compasso != 1 e compasso < 4"), [2, 3]);
    assert_eq!(pick("compasso == 1 ou compasso == 8"), [1, 8]);
    assert_eq!(pick("não par(compasso)"), [1, 3, 5, 7]);
    assert_eq!(
        pick("ímpar(compasso) e (compasso > 4 ou compasso == 1)"),
        [1, 5, 7]
    );
    assert_eq!(pick("(compasso - 1) mod 4 == 0"), [1, 5]);
    // Values in conditions, and the three languages.
    let src = format!("seja metade = 4\n{GROOVE}if bar >= metade and not even(bar): add crash");
    assert!(messages(&src).is_empty(), "{:?}", messages(&src));
}

#[test]
fn the_section_playing() {
    let src = "section a { m = | dó4 _ _ _ | }\nsection b { m = | ré4 _ _ _ | }\nform: a b x2\nse seção == b: m.transpose +12 st";
    assert_eq!(notes(src, 3), [(1, 60), (2, 74), (3, 74)]);
    let m = messages(
        "section a { m = | dó4 _ _ _ | }\nform: a\nse seção == refrao: m.transpose +12 st",
    );
    assert!(
        matches!(&m[..], [Message::NoSuchSection { name, .. }] if name == "refrao"),
        "{m:?}"
    );
}

#[test]
fn chance_is_reproducible_and_keyed_by_place() {
    let src = format!("seed 7\n{GROOVE}se acaso 50%: adicione crash");
    let a = events(&src, 16);
    // Something happens, and not everywhere.
    let crashes = a.iter().filter(|e| e.contains("Crash")).count();
    assert!(crashes > 0 && crashes < 16, "{crashes}");
    // A comment above or another line does not change it; the seed does.
    assert_eq!(
        events(&format!("// acaso\nbaixo = | c2 _ _ _ |\n{src}"), 16)
            .into_iter()
            .filter(|e| !e.ends_with(" baixo"))
            .collect::<Vec<_>>(),
        a
    );
    assert_ne!(events(&src.replace("seed 7", "seed 8"), 16), a);
    // `senão` takes the same draw, the other way.
    let both = events(
        &format!("seed 7\n{GROOVE}se acaso 50%: adicione crash senão: adicione fill"),
        16,
    );
    for bar in 1..=16 {
        let has = |what: &str| {
            both.iter()
                .any(|e| e.starts_with(&format!("{bar} ")) && e.contains(what))
        };
        assert!(has("Crash") != has("Snare"), "bar {bar}");
    }
}

#[test]
fn a_number_under_a_condition_comes_and_goes() {
    let src = "bass = | c2 _ _ _ |\nbass.volume = 1\nse par(compasso): bass.volume = 0.5";
    let c = compile(src);
    assert!(c.diagnostics.is_empty(), "{:?}", c.diagnostics);
    let sets: Vec<(i64, f64)> = render(&c.piece, &Options::default(), 1, 5)
        .events
        .iter()
        .filter_map(|e| match &e.kind {
            EventKind::Param { id, value, .. } if id == "volume" => Some((e.bar, *value)),
            _ => None,
        })
        .collect();
    // Set in bar 2, back to what the part is set up with in bar 3, and so on.
    assert_eq!(sets.iter().map(|(b, _)| *b).collect::<Vec<_>>(), [2, 3, 4]);
}

#[test]
fn condition_mistakes_are_told() {
    for (src, want) in [
        ("se\nm = | c4 _ _ _ |", Message::NotACondition),
        (
            &*format!("{GROOVE}se compasso: toque fill"),
            Message::NotACondition,
        ),
        (
            &*format!("{GROOVE}se compasso = 2: toque fill"),
            Message::SingleEquals,
        ),
        (
            &*format!("{GROOVE}se compasso == dó4: toque fill"),
            Message::CompareKinds {
                left: Val::Num(Ratio::int(1)),
                right: Val::Note(60),
            },
        ),
        (&*format!("{GROOVE}se compasso == 2:"), Message::IfEmpty),
        (
            &*format!("{GROOVE}senão: toque fill"),
            Message::ElseWithoutIf,
        ),
        (
            &*format!("{GROOVE}senão {{\n  toque fill\n}}"),
            Message::ElseWithoutIf,
        ),
        ("se compasso == 2: m = | c4 _ _ _ |", Message::CondKind),
        (
            &*format!("{GROOVE}se compasso == 2: no compasso 3: toque fill"),
            Message::CondWithTime,
        ),
        (
            &*format!("{GROOVE}se volta == 2: toque fill"),
            Message::LoopWithoutRound,
        ),
        (
            &*format!("{GROOVE}se acaso 150%: toque fill"),
            Message::ChancePercent,
        ),
    ] {
        let m = messages(src);
        assert!(m.contains(&want), "{src}\n  want {want:?}\n  got {m:?}");
        for lang in [Lang::Pt, Lang::Es, Lang::En] {
            assert!(!want.text(lang).is_empty());
        }
    }
    // A line or a part called `se` or `si` keeps its meaning.
    assert!(messages("si = | c4 _ _ _ |").is_empty());
    assert!(messages("se = | c4 _ _ _ |\nse: fora").is_empty());
}

#[test]
fn a_condition_in_a_bar_chooses_beats() {
    let src = "m = | dó4 _ se ímpar(volta): mi4 sol4 senão: sol4 mi4 |";
    assert_eq!(
        notes(src, 3),
        [
            (1, 60),
            (1, 64),
            (1, 67),
            (2, 60),
            (2, 67),
            (2, 64),
            (3, 60),
            (3, 64),
            (3, 67)
        ]
    );
    // Each beat asks for itself: `tempo` is the beat where it falls.
    let src = "m = | se tempo > 2: dó4 dó4 dó4 dó4 senão: ré4 ré4 ré4 ré4 |";
    assert_eq!(
        notes(src, 1).iter().map(|(_, n)| *n).collect::<Vec<_>>(),
        [62, 62, 60, 60]
    );
    // Without `senão`, rests.
    let src = "m = | dó4 dó4 se par(compasso): mi4 mi4 |";
    assert_eq!(
        notes(src, 2),
        [(1, 60), (1, 60), (2, 60), (2, 60), (2, 64), (2, 64)]
    );
    // In English and Spanish.
    let en = "m = | c4 _ if odd(loop): e4 g4 else: g4 e4 |";
    let es = "m = | do4 _ si impar(vuelta): mi4 sol4 sino: sol4 mi4 |";
    assert_eq!(notes(en, 2), notes(es, 2));
    // `si` as a note stays a note.
    assert_eq!(notes("m = | sol4 si lá dó5 |", 1).len(), 4);
    assert!(
        messages("m = | se par(volta): dó4 dó4 senão: ré4 |").contains(&Message::IfBeats {
            then: 2,
            otherwise: 1
        })
    );
}

#[test]
fn chance_in_a_bar_is_one_draw_for_all_its_beats() {
    let src = "seed 3\nm = | se acaso 50%: dó4 dó4 dó4 dó4 senão: ré4 ré4 ré4 ré4 |";
    let n = notes(src, 16);
    for bar in 1..=16 {
        let these: Vec<u8> = n
            .iter()
            .filter(|(b, _)| *b == bar)
            .map(|(_, n)| *n)
            .collect();
        assert!(these.iter().all(|x| *x == these[0]), "bar {bar}: {these:?}");
    }
    let firsts: Vec<u8> = (1..=16)
        .map(|b| n.iter().find(|(x, _)| *x == b).unwrap().1)
        .collect();
    assert!(firsts.contains(&60) && firsts.contains(&62), "{firsts:?}");
}
