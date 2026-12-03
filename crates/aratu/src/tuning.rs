// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Alesson Lucas Oliveira de Queiroz. Terms: LICENSE and NOTICE.md.
//! The tuning of a piece: `tuning: werckmeister iii`, `tuning: 19-edo`,
//! `tuning: just in D, A = 415 Hz`. Manguebyte's engine plays it; the
//! language goes on writing keys, so nothing it checks or schedules
//! depends on the tuning.

use crate::theory::{accidentals, note_name};

/// How the octave is divided.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Scale {
    /// Equal steps to the octave: 12 is the piano's.
    Equal(u32),
    /// A historical temperament, or just intonation, by its name in
    /// Manguebyte's engine.
    Temperament(&'static str),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tuning {
    pub scale: Scale,
    /// The temperament's root, a pitch class; `None` takes the tonic of
    /// the piece's key, or C.
    pub root: Option<i32>,
    /// The key that sounds `reference_hz`, numbered as MIDI numbers it.
    pub reference_key: i32,
    pub reference_hz: f64,
}

/// The most equal steps to the octave a tuning may have.
pub const MAX_DIVISIONS: u32 = 144;

/// The temperaments by their names in the three languages, folded, with
/// their names in the engine. Werckmeister and Kirnberger are their
/// third temperaments, the ones played today.
const TEMPERAMENTS: &[(&[&str], &str)] = &[
    (&["pythagorean", "pitagorica", "pitagorico"], "pythagorean"),
    (
        &["meantone", "mesotonica", "mesotonico"],
        "quarter_comma_meantone",
    ),
    (&["werckmeister"], "werckmeister_iii"),
    (&["kirnberger"], "kirnberger_iii"),
    (&["vallotti"], "vallotti"),
    (&["young"], "young"),
    (&["just", "justa"], "just"),
];

impl Default for Tuning {
    fn default() -> Self {
        Tuning {
            scale: Scale::Equal(12),
            root: None,
            reference_key: 69,
            reference_hz: 440.0,
        }
    }
}

impl Tuning {
    /// `werckmeister iii`, `meantone in D`, `19-edo`, `equal 31`,
    /// `A = 415 Hz`, `just in G, A4 = 432`: the scale, its root after
    /// `in` (`em`, `en`), and a reference after a comma, in any order.
    pub fn parse(text: &str) -> Option<Tuning> {
        let mut tuning = Tuning::default();
        let mut scale = None;
        let mut reference = false;
        for clause in text.split(',') {
            let clause = clause.trim();
            if clause.is_empty() {
                return None;
            }
            if let Some((left, right)) = clause.split_once('=') {
                if reference {
                    return None;
                }
                let (key, hz) = parse_reference(left.trim(), right.trim())?;
                tuning.reference_key = key;
                tuning.reference_hz = hz;
                reference = true;
                continue;
            }
            let words: Vec<&str> = clause.split_whitespace().collect();
            let mut i = 0;
            while i < words.len() {
                let word = crate::words::fold(words[i]);
                if matches!(word.as_str(), "in" | "em" | "en") {
                    let root = words.get(i + 1).and_then(|w| pitch_class(w))?;
                    if tuning.root.replace(root).is_some() {
                        return None;
                    }
                    i += 2;
                    continue;
                }
                if scale.is_some() {
                    return None;
                }
                if let Some(n) = divisions(&word, words.get(i + 1).copied()) {
                    let (n, used) = n;
                    scale = Some(Scale::Equal(n));
                    i += used;
                    continue;
                }
                if matches!(word.as_str(), "equal" | "igual") {
                    match words.get(i + 1).and_then(|w| w.parse::<u32>().ok()) {
                        Some(n) => {
                            scale = Some(Scale::Equal(n));
                            i += 2;
                        }
                        None => {
                            scale = Some(Scale::Equal(12));
                            i += 1;
                        }
                    }
                    continue;
                }
                let (_, name) = TEMPERAMENTS
                    .iter()
                    .find(|(said, _)| said.contains(&word.as_str()))?;
                scale = Some(Scale::Temperament(name));
                i += 1;
                // Werckmeister III, Kirnberger 3: the number is their own.
                if matches!(*name, "werckmeister_iii" | "kirnberger_iii")
                    && words
                        .get(i)
                        .is_some_and(|w| matches!(crate::words::fold(w).as_str(), "iii" | "3"))
                {
                    i += 1;
                }
            }
        }
        if let Some(scale) = scale {
            tuning.scale = scale;
        } else if !reference {
            return None;
        }
        match tuning.scale {
            Scale::Equal(n) if n == 0 || n > MAX_DIVISIONS => return None,
            Scale::Equal(_) if tuning.root.is_some() => return None,
            _ => {}
        }
        Some(tuning)
    }

    /// The tuning as it is written in English, with what it takes from the
    /// key: `werckmeister iii in C`, `19-edo, A = 432 Hz`, `12-edo`.
    pub fn describe(&self, key: Option<crate::theory::Key>) -> String {
        const NAMES: [&str; 12] = [
            "C", "C#", "D", "Eb", "E", "F", "F#", "G", "Ab", "A", "Bb", "B",
        ];
        let mut text = match self.scale {
            Scale::Equal(n) => format!("{n}-edo"),
            Scale::Temperament(name) => format!(
                "{} in {}",
                name.replace('_', " "),
                NAMES[self.root_in(key).rem_euclid(12) as usize]
            ),
        };
        if (self.reference_key, self.reference_hz) != (69, 440.0) {
            let note = NAMES[self.reference_key.rem_euclid(12) as usize];
            let octave = self.reference_key.div_euclid(12) - 1;
            text.push_str(&format!(", {note}{octave} = {} Hz", self.reference_hz));
        }
        text
    }

    /// The temperament's root: its own, else the tonic of `key`, else C.
    pub fn root_in(&self, key: Option<crate::theory::Key>) -> i32 {
        self.root.or(key.map(|k| k.tonic)).unwrap_or(0)
    }
}

/// `19-edo`, `19edo`, `19-tet`, or `19` followed by `edo` or `tet`: the
/// steps, and how many words they took.
fn divisions(word: &str, next: Option<&str>) -> Option<(u32, usize)> {
    for suffix in ["-edo", "edo", "-tet", "tet"] {
        if let Some(n) = word.strip_suffix(suffix).and_then(|n| n.parse().ok()) {
            return Some((n, 1));
        }
    }
    let n = word.parse().ok()?;
    let next = crate::words::fold(next?);
    matches!(next.as_str(), "edo" | "tet").then_some((n, 2))
}

/// A note name with its accidentals and nothing after: `D`, `F#`, `sib`.
fn pitch_class(word: &str) -> Option<i32> {
    let (pc, _, len) = note_name(word)?;
    let (acc, alen) = accidentals(&word[len..]);
    (len + alen == word.len()).then_some((pc + acc).rem_euclid(12))
}

/// `A = 415 Hz`, `A4 = 432`, `lá = 415`: the key (octave 4 when none is
/// written) and the frequency it sounds.
fn parse_reference(left: &str, right: &str) -> Option<(i32, f64)> {
    let (pc, _, len) = note_name(left)?;
    let (acc, alen) = accidentals(&left[len..]);
    let octave = match left[len + alen..].trim() {
        "" => 4,
        o => o.parse::<i32>().ok()?,
    };
    let key = (octave + 1) * 12 + pc + acc;
    let right = right.trim();
    let number = right
        .strip_suffix("Hz")
        .or_else(|| right.strip_suffix("hz"))
        .unwrap_or(right)
        .trim();
    let hz: f64 = number.parse().ok()?;
    ((0..=127).contains(&key) && hz.is_finite() && (20.0..=20_000.0).contains(&hz))
        .then_some((key, hz))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn temperaments_equal_steps_and_references() {
        let t = Tuning::parse("werckmeister iii").unwrap();
        assert_eq!(t.scale, Scale::Temperament("werckmeister_iii"));
        assert_eq!((t.root, t.reference_key, t.reference_hz), (None, 69, 440.0));
        let t = Tuning::parse("Meantone in D, A = 415 Hz").unwrap();
        assert_eq!(t.scale, Scale::Temperament("quarter_comma_meantone"));
        assert_eq!(
            (t.root, t.reference_key, t.reference_hz),
            (Some(2), 69, 415.0)
        );
        assert_eq!(Tuning::parse("19-edo").unwrap().scale, Scale::Equal(19));
        assert_eq!(Tuning::parse("31 edo").unwrap().scale, Scale::Equal(31));
        assert_eq!(Tuning::parse("igual 24").unwrap().scale, Scale::Equal(24));
        let t = Tuning::parse("justa em sib, lá4 = 432").unwrap();
        assert_eq!(t.scale, Scale::Temperament("just"));
        assert_eq!(
            (t.root, t.reference_key, t.reference_hz),
            (Some(10), 69, 432.0)
        );
        // A reference alone: twelve equal steps at another pitch.
        let t = Tuning::parse("A = 432").unwrap();
        assert_eq!((t.scale, t.reference_hz), (Scale::Equal(12), 432.0));
        let t = Tuning::parse("pitagórica en Re").unwrap();
        assert_eq!(
            (t.scale, t.root),
            (Scale::Temperament("pythagorean"), Some(2))
        );
    }

    #[test]
    fn what_is_not_a_tuning() {
        for text in [
            "",
            "werckmeister just",
            "0-edo",
            "1000-edo",
            "19-edo in D",
            "meantone in H",
            "A = 0",
            "A = 415, A = 440",
            "kirnberger iv",
            "equal temperament please",
        ] {
            assert_eq!(Tuning::parse(text), None, "{text}");
        }
    }

    #[test]
    fn the_root_comes_from_the_key_when_not_written() {
        let t = Tuning::parse("just").unwrap();
        let key = crate::theory::Key::parse("G major");
        assert_eq!(t.root_in(key), 7);
        assert_eq!(t.root_in(None), 0);
        assert_eq!(Tuning::parse("just in E").unwrap().root_in(key), 4);
    }

    #[test]
    fn a_tuning_is_described_as_written_in_english() {
        let key = crate::theory::Key::parse("D minor");
        assert_eq!(Tuning::default().describe(None), "12-edo");
        assert_eq!(
            Tuning::parse("werckmeister").unwrap().describe(key),
            "werckmeister iii in D"
        );
        assert_eq!(
            Tuning::parse("19-edo, A = 432 Hz").unwrap().describe(None),
            "19-edo, A4 = 432 Hz"
        );
    }
}
