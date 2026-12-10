// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Alesson Lucas Oliveira de Queiroz. Terms: LICENSE and NOTICE.md.
//! Teaching levels: what each part of the language needs, so the editor can
//! tell a student who writes something the class has not reached yet which
//! level and which lesson bring it, and leave its words plain until then.
//!
//! The levels are chosen in the editor, never written in the piece, and a
//! piece plays the same at every level: this module only says where each
//! construct is used.
//!
//! 1. Notation: everything in lessons 1 to 23 (bars, drums, notes, chords,
//!    motifs and `x4`, form, sound, mix).
//! 2. Names and repetition: `seja`, `mostrar`, loops (`para`), `a cada N
//!    tempos`.
//! 3. Values and functions: sums, the values that change as the music plays
//!    (`compasso`, `volta`, `tempo`, `seção`), parameters.
//! 4. Decisions: `se`, `senão`, comparisons, `acaso`.

use crate::span::Span;
use std::cell::RefCell;

/// A part of the language that comes after notation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Feature {
    /// `seja passo = 2`
    Let,
    /// `mostrar passo`
    Show,
    /// `para i de 1 a 4`, `para cada x em [..]`
    Loop,
    /// `a cada 2 tempos: …`
    EveryBeats,
    /// `passo * 2`, `compasso mod 4`
    Arithmetic,
    /// `compasso`, `volta`, `tempo`, `seção` in an expression.
    Builtin,
    /// `motivo subida(n)`, `padrão virada(forca)`
    Parameters,
    /// `se …:`, `senão:`, comparisons, `acaso 30%`
    Decision,
}

impl Feature {
    pub const ALL: [Feature; 8] = [
        Feature::Let,
        Feature::Show,
        Feature::Loop,
        Feature::EveryBeats,
        Feature::Arithmetic,
        Feature::Builtin,
        Feature::Parameters,
        Feature::Decision,
    ];

    /// The level that brings it.
    pub fn level(self) -> u8 {
        match self {
            Feature::Let | Feature::Show | Feature::Loop | Feature::EveryBeats => 2,
            Feature::Arithmetic | Feature::Builtin | Feature::Parameters => 3,
            Feature::Decision => 4,
        }
    }

    /// The lesson of the book that teaches it.
    pub fn lesson(self) -> u8 {
        match self {
            Feature::Let | Feature::Show | Feature::Arithmetic | Feature::Builtin => 24,
            Feature::Loop | Feature::EveryBeats | Feature::Parameters => 25,
            Feature::Decision => 26,
        }
    }

    /// Its name for the editor, which words it in the student's language.
    pub fn name(self) -> &'static str {
        match self {
            Feature::Let => "let",
            Feature::Show => "show",
            Feature::Loop => "loop",
            Feature::EveryBeats => "everyBeats",
            Feature::Arithmetic => "arithmetic",
            Feature::Builtin => "builtin",
            Feature::Parameters => "parameters",
            Feature::Decision => "decision",
        }
    }
}

/// Where a piece uses a feature.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Use {
    pub span: Span,
    pub feature: Feature,
}

thread_local! {
    /// Filled while [`uses`] reads a piece; `None` otherwise, when noting
    /// a use costs nothing.
    static SEEN: RefCell<Option<Vec<Use>>> = const { RefCell::new(None) };
}

/// Notes that the piece being read uses `feature` at `span`.
pub(crate) fn saw(span: Span, feature: Feature) {
    SEEN.with(|s| {
        if let Some(v) = s.borrow_mut().as_mut() {
            v.push(Use { span, feature });
        }
    });
}

/// Every use of a feature after notation in a piece, in order of place.
pub fn uses(src: &str) -> Vec<Use> {
    SEEN.with(|s| *s.borrow_mut() = Some(Vec::new()));
    let _ = crate::parse::parse(src);
    let mut v = SEEN.with(|s| s.borrow_mut().take()).unwrap_or_default();
    v.retain(|u| u.span.end <= src.len() && u.span.start <= u.span.end);
    v.sort_by_key(|u| (u.span.start, u.span.end, u.feature));
    v.dedup();
    v
}

/// The keywords that come after notation, by their name in `words.rs`,
/// with the level that brings them. Every other keyword is level 1.
pub const KEYWORDS: &[(&str, u8)] = &[
    ("let", 2),
    ("show", 2),
    ("for", 2),
    ("each", 2),
    ("builtin:bar", 3),
    ("builtin:loop", 3),
    ("builtin:beat", 3),
    ("builtin:section", 3),
    ("if", 4),
    ("else", 4),
    ("or", 4),
    ("not", 4),
    ("chance", 4),
    ("even", 4),
    ("odd", 4),
];

/// The level from which a written word is a keyword: the lowest of the
/// keywords it stands for (`cada` is `every` from level 1 and `each` from
/// level 2, so it is a keyword from level 1). `mod` comes with sums.
pub fn word_level(word: &str) -> u8 {
    let w = crate::words::fold(word);
    if w == "mod" {
        return 3;
    }
    let of = |kw: &str| {
        KEYWORDS
            .iter()
            .find(|(k, _)| *k == kw)
            .map_or(1, |(_, l)| *l)
    };
    let mut level = None::<u8>;
    let mut see = |l: u8| level = Some(level.map_or(l, |x| x.min(l)));
    for (kw, said) in crate::words::SYNONYMS {
        if *kw == w || said.contains(&w.as_str()) {
            see(of(kw));
        }
    }
    for (kw, said) in crate::words::BUILTINS {
        if *kw == w || said.contains(&w.as_str()) {
            see(of(&format!("builtin:{kw}")));
        }
    }
    level.unwrap_or(1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_come_at_their_level() {
        assert_eq!(word_level("seja"), 2);
        assert_eq!(word_level("mostrar"), 2);
        assert_eq!(word_level("se"), 4);
        assert_eq!(word_level("senão"), 4);
        assert_eq!(word_level("mod"), 3);
        // Also a keyword of notation: from level 1.
        assert_eq!(word_level("cada"), 1);
        assert_eq!(word_level("compasso"), 1);
        assert_eq!(word_level("volta"), 1);
        assert_eq!(word_level("acaso"), 1);
        assert_eq!(word_level("toque"), 1);
    }

    #[test]
    fn uses_in_a_piece() {
        let src = "seja passo = 2\nsea x = 3 * passo\nse par(compasso): toque base";
        let found: Vec<Feature> = uses(src).iter().map(|u| u.feature).collect();
        for f in [
            Feature::Let,
            Feature::Arithmetic,
            Feature::Builtin,
            Feature::Decision,
        ] {
            assert!(found.contains(&f), "{f:?} in {found:?}");
        }
        assert!(uses("bd = b - b -\nhh = c c c c").is_empty());
    }
}
