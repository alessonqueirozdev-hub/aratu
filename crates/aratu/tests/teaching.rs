// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Alesson Lucas Oliveira de Queiroz. Terms: LICENSE and NOTICE.md.
//! Phase 4, teaching: `mostrar` (`muestra`, `show`), which writes values in
//! the editor's console as the piece plays without changing a sound.

use aratu::compile;
use aratu::diag::{Lang, Message, Used};
use aratu::schedule::{Options, render};

const GROOVE: &str = "padrão base { chimbal = cc cc cc cc; bumbo = b - b - }\ntoque base\n";

/// What the console gets over `bars` bars: (bar, text, changed).
fn printed(src: &str, bars: i64) -> Vec<(i64, String, bool)> {
    let c = compile(src);
    let problems: Vec<_> = c.diagnostics.iter().map(|d| d.text(Lang::Pt)).collect();
    assert!(problems.is_empty(), "{src}: {problems:?}");
    render(&c.piece, &Options::default(), 1, bars + 1)
        .printed
        .into_iter()
        .map(|p| (p.bar, p.text, p.changed))
        .collect()
}

/// What the console writes: the lines that are new.
fn console(src: &str, bars: i64) -> Vec<String> {
    printed(src, bars)
        .into_iter()
        .filter(|(_, _, changed)| *changed)
        .map(|(bar, text, _)| format!("{bar}: {text}"))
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
fn a_value_that_stays_is_written_once() {
    let src = format!("{GROOVE}seja passo = 3\nmostrar passo");
    assert_eq!(console(&src, 4), ["1: passo = 3"]);
    // It is there at every bar, for the editor to write it again when the
    // text changes while playing.
    assert_eq!(printed(&src, 4).len(), 4);
}

#[test]
fn a_value_that_moves_is_written_at_each_bar() {
    let src = format!("{GROOVE}mostrar compasso mod 4");
    assert_eq!(
        console(&src, 5),
        [
            "1: compasso mod 4 = 1",
            "2: compasso mod 4 = 2",
            "3: compasso mod 4 = 3",
            "4: compasso mod 4 = 0",
            "5: compasso mod 4 = 1",
        ]
    );
    let src = format!("{GROOVE}mostrar 200 Hz * (compasso mod 2 + 1)");
    assert_eq!(
        console(&src, 2),
        [
            "1: 200 Hz * (compasso mod 2 + 1) = 400 Hz",
            "2: 200 Hz * (compasso mod 2 + 1) = 200 Hz",
        ]
    );
    let src = "pattern base { hh = c c c c }\nplay base\nshow bar * 2";
    assert_eq!(console(src, 2), ["1: bar * 2 = 2", "2: bar * 2 = 4"]);
    let src = "patrón base { hh = c c c c }\ntoca base\nmuestra compás";
    assert_eq!(console(src, 2), ["1: compás = 1", "2: compás = 2"]);
}

#[test]
fn notes_and_lengths_in_the_pieces_language() {
    let src = format!("{GROOVE}seja raiz = lá2\nmostrar raiz + 2");
    assert_eq!(console(&src, 1), ["1: raiz + 2 = dó3"]);
    let src = "pattern base { hh = c c c c }\nplay base\nlet root = a2\nshow root + 2";
    assert_eq!(console(src, 1), ["1: root + 2 = c3"]);
    let src = format!("{GROOVE}seja passo = 2 tempos\nmostrar passo * 2");
    assert_eq!(console(&src, 1), ["1: passo * 2 = 4 tempos"]);
    let src = format!("{GROOVE}seja passo = 1 compasso\nmostrar passo");
    assert_eq!(console(&src, 1), ["1: passo = 1 compasso"]);
}

#[test]
fn alone_it_shows_the_bar_and_the_section() {
    let src = format!("{GROOVE}mostrar");
    assert_eq!(console(&src, 2), ["1: compasso = 1", "2: compasso = 2"]);
    let src = "seção verso { chimbal = cc cc cc cc }\nseção refrão { bumbo = b b b b }\nforma: verso refrão\nmostrar";
    assert_eq!(
        console(src, 2),
        [
            "1: compasso = 1 · seção = verso",
            "2: compasso = 2 · seção = refrão"
        ]
    );
    let src = "seção verso { chimbal = cc cc cc cc }\nseção refrão { bumbo = b b b b }\nforma: verso x2 refrão\nmostrar seção";
    assert_eq!(console(src, 3), ["1: seção = verso", "3: seção = refrão"]);
}

#[test]
fn where_and_when_it_holds() {
    let src = format!("{GROOVE}se par(compasso): mostrar compasso");
    assert_eq!(console(&src, 4), ["2: compasso = 2", "4: compasso = 4"]);
    let src = format!("{GROOVE}no compasso 3: mostrar compasso");
    assert_eq!(console(&src, 4), ["3: compasso = 3", "4: compasso = 4"]);
    let src = format!("{GROOVE}do compasso 2 ao 3: mostrar compasso");
    assert_eq!(console(&src, 4), ["2: compasso = 2", "3: compasso = 3"]);
    let src = format!("{GROOVE}a cada 2 compassos: mostrar compasso");
    assert_eq!(console(&src, 4), ["2: compasso = 2", "4: compasso = 4"]);
    let src = format!("{GROOVE}para i de 1 a 2 {{\n  no compasso i * 2: mostrar i\n}}");
    assert_eq!(console(&src, 4), ["2: i = 1", "4: i = 2"]);
}

#[test]
fn it_changes_no_sound() {
    let with = compile(&format!(
        "{GROOVE}seja passo = 3\nmostrar passo\nmostrar compasso\nmostrar"
    ));
    let without = compile(GROOVE);
    let a = render(&with.piece, &Options::default(), 1, 9).events;
    let b = render(&without.piece, &Options::default(), 1, 9).events;
    assert_eq!(a.len(), b.len());
    for (x, y) in a.iter().zip(&b) {
        assert_eq!(
            (x.bar, x.beat, &x.kind, x.time),
            (y.bar, y.beat, &y.kind, y.time)
        );
    }
}

#[test]
fn what_it_cannot_show_is_told() {
    let src = "motivo riff = [dó4 ré4]\nmostrar riff";
    assert!(messages(src).contains(&Message::ShowNotValue {
        name: "riff".into(),
        by: Used::Motif,
    }));
    assert!(messages(&format!("{GROOVE}mostrar volta")).contains(&Message::LoopWithoutRound));
    assert!(messages(&format!("{GROOVE}mostrar tempo")).contains(&Message::BeatOutsideBar));
    assert!(
        messages("padrão base {\n  chimbal = cc cc cc cc\n  mostrar compasso\n}\ntoque base")
            .contains(&Message::PrintInBlock)
    );
    assert!(matches!(
        messages(&format!("{GROOVE}mostrar passo"))[..],
        [Message::UnknownValue { .. }]
    ));
}

// ---- Levels ---------------------------------------------------------------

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

/// Each lesson of the book uses only what its level brings: lessons 1 to
/// 23 are notation (level 1), 24 and 25 values, names, loops and functions
/// (levels 2 and 3), 26 decisions (level 4). And each feature names the
/// lesson that teaches it.
#[test]
fn each_lesson_uses_what_its_level_brings() {
    use aratu::level::{Feature, uses};
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../book");
    let mut seen = std::collections::BTreeSet::new();
    for lang in ["pt", "es", "en"] {
        for e in std::fs::read_dir(root.join(lang).join("learn")).unwrap() {
            let p = e.unwrap().path();
            let name = p.file_name().unwrap().to_string_lossy().to_string();
            let Ok(lesson) = name[..2].parse::<u8>() else {
                continue;
            };
            let most = match lesson {
                0..=23 => 1,
                24 | 25 => 3,
                _ => 4,
            };
            for (i, b) in blocks(&std::fs::read_to_string(&p).unwrap())
                .iter()
                .enumerate()
            {
                for u in uses(b) {
                    assert!(
                        u.feature.level() <= most,
                        "{name} block {}: {:?} ({}) is level {}, after the lesson's {most}",
                        i + 1,
                        u.feature,
                        &b[u.span.start..u.span.end],
                        u.feature.level()
                    );
                    assert!(
                        u.feature.lesson() <= lesson.max(24),
                        "{name}: {:?}",
                        u.feature
                    );
                    if lang == "pt" {
                        seen.insert((u.feature, lesson));
                    }
                }
            }
        }
    }
    // Every feature is in the lesson that the editor names for it.
    for f in Feature::ALL {
        assert!(
            seen.contains(&(f, f.lesson())),
            "{f:?} is not used in lesson {}: {seen:?}",
            f.lesson()
        );
    }
}
