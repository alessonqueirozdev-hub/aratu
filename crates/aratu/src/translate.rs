// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Alesson Lucas Oliveira de Queiroz. Terms: LICENSE and NOTICE.md.
//! The same piece in another language: each keyword the parser read,
//! written as the other language writes it, and nothing else touched
//! (names, notes, numbers, comments, spaces). And which languages a piece's
//! keywords are written in, to tell a piece that mixes them.
//!
//! The parser keeps where it read each keyword and as what (`Ast::said`,
//! from `Cursor::said`), so a word is changed only where it is a keyword:
//! `tempo` the tempo becomes `andamento`, `tempo` the beat stays `tempo`,
//! a line called `tempo` stays as it is.

use crate::diag::Lang;
use crate::span::Span;
use crate::words::fold;

/// How each keyword is written in English, Portuguese and Spanish. A name
/// after `@` is the keyword in one place (`to@range`: the `to` of
/// `from bar 9 to 16`, `ao`, `hasta el`).
pub const SPELLINGS: &[(&str, [&str; 3])] = &[
    ("at", ["at", "no", "en el"]),
    ("bar", ["bar", "compasso", "compás"]),
    ("bars", ["bars", "compassos", "compases"]),
    ("beat", ["beat", "tempo", "tiempo"]),
    ("beats", ["beats", "tempos", "tiempos"]),
    ("eighth", ["eighth", "colcheia", "corchea"]),
    ("eighths", ["eighths", "colcheias", "corcheas"]),
    ("sixteenth", ["sixteenth", "semicolcheia", "semicorchea"]),
    (
        "sixteenths",
        ["sixteenths", "semicolcheias", "semicorcheas"],
    ),
    ("from@range", ["from", "do", "desde el"]),
    ("to@range", ["to", "ao", "hasta el"]),
    ("every", ["every", "a cada", "cada"]),
    ("first", ["first", "primeiro", "primero"]),
    ("last", ["last", "último", "último"]),
    ("now", ["now", "agora", "ahora"]),
    ("play", ["play", "toque", "toca"]),
    ("add", ["add", "adicione", "añade"]),
    ("once", ["once", "uma vez", "una vez"]),
    ("pattern", ["pattern", "padrão", "patrón"]),
    ("section", ["section", "seção", "sección"]),
    ("motif", ["motif", "motivo", "motivo"]),
    ("row", ["row", "série", "serie"]),
    ("list", ["list", "lista", "lista"]),
    ("form", ["form", "forma", "forma"]),
    ("meter", ["meter", "compasso", "compás"]),
    ("tempo", ["tempo", "andamento", "pulso"]),
    ("key", ["key", "tom", "tono"]),
    ("tuning", ["tuning", "afinação", "afinación"]),
    ("pickup", ["pickup", "anacruse", "anacrusa"]),
    ("seed", ["seed", "semente", "semilla"]),
    ("to", ["to", "até", "hasta"]),
    ("over", ["over", "em", "en"]),
    ("back", ["back", "volta", "vuelta"]),
    ("loop", ["loop", "repete", "repite"]),
    ("octave", ["octave", "oitava", "octava"]),
    ("octaves", ["octaves", "oitavas", "octavas"]),
    ("all", ["all", "todos", "todos"]),
    ("random", ["random", "acaso", "azar"]),
    ("out", ["out", "fora", "fuera"]),
    ("in", ["in", "dentro", "dentro"]),
    ("humanize", ["humanize", "humanizar", "humanizar"]),
    ("up", ["up", "sobe", "sube"]),
    ("down", ["down", "desce", "baja"]),
    ("updown", ["updown", "sobedesce", "subeybaja"]),
    ("and", ["and", "e", "y"]),
    ("triplets", ["triplets", "tercinas", "tresillos"]),
    ("duck", ["duck", "abaixa", "agacha"]),
    ("by", ["by", "com", "con"]),
    ("rotate", ["rotate", "girar", "rotar"]),
    ("density", ["density", "densidade", "densidad"]),
    ("velocity", ["velocity", "intensidade", "intensidad"]),
    ("transpose", ["transpose", "transpor", "transponer"]),
    ("augment", ["augment", "aumentar", "aumentar"]),
    ("diminish", ["diminish", "diminuir", "disminuir"]),
    ("fast", ["fast", "rápido", "rápido"]),
    ("slow", ["slow", "lento", "lento"]),
    ("echo", ["echo", "eco", "eco"]),
    ("wave", ["wave", "onda", "onda"]),
    ("roll", ["roll", "rolo", "rollo"]),
    ("breakdown", ["breakdown", "quebra", "quiebre"]),
    ("drop", ["drop", "queda", "caída"]),
    ("build", ["build", "subida", "subida"]),
    ("groove", ["groove", "levada", "ritmo"]),
    ("let", ["let", "seja", "sea"]),
    ("degrees", ["degrees", "graus", "grados"]),
    ("degree", ["degree", "grau", "grado"]),
    ("for", ["for", "para", "para"]),
    ("each", ["each", "cada", "cada"]),
    ("member", ["in", "em", "en"]),
    ("from@loop", ["in", "de", "de"]),
    ("to@loop", ["to", "a", "a"]),
    ("if", ["if", "se", "si"]),
    ("else", ["else", "senão", "sino"]),
    ("or", ["or", "ou", "o"]),
    ("not", ["not", "não", "no"]),
    ("chance", ["chance", "acaso", "azar"]),
    ("even", ["even", "par", "par"]),
    ("odd", ["odd", "ímpar", "impar"]),
    ("show", ["show", "mostrar", "muestra"]),
    ("builtin:bar", ["bar", "compasso", "compás"]),
    ("builtin:loop", ["loop", "volta", "vuelta"]),
    ("builtin:beat", ["beat", "tempo", "tiempo"]),
    ("builtin:section", ["section", "seção", "sección"]),
];

fn index(lang: Lang) -> usize {
    match lang {
        Lang::En => 0,
        Lang::Pt => 1,
        Lang::Es => 2,
    }
}

/// How the keyword `kw` (as `Ast::said` names it) is written in `lang`.
pub fn spelling(kw: &str, lang: Lang) -> Option<&'static str> {
    SPELLINGS
        .iter()
        .find(|(k, _)| *k == kw)
        .map(|(_, s)| s[index(lang)])
}

/// The keywords of a piece, where they are written and as what.
pub fn keywords(src: &str) -> Vec<(Span, String)> {
    let (ast, _) = crate::parse::parse(src);
    ast.said
}

/// The piece with every keyword written in `to`.
pub fn translate(src: &str, to: Lang) -> String {
    let mut out = String::with_capacity(src.len());
    let mut at = 0;
    for (span, kw) in keywords(src) {
        let Some(new) = spelling(&kw, to) else {
            continue;
        };
        if span.start < at
            || span.end > src.len()
            || !src.is_char_boundary(span.start)
            || !src.is_char_boundary(span.end)
        {
            continue;
        }
        out.push_str(&src[at..span.start]);
        out.push_str(new);
        at = span.end;
    }
    out.push_str(&src[at..]);
    out
}

/// How many keywords of a piece are written only as English, Portuguese
/// and Spanish write them (`toque` counts for Portuguese, `tempo` for none,
/// since English and Portuguese both write it so).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Languages {
    pub en: usize,
    pub pt: usize,
    pub es: usize,
}

impl Languages {
    /// Whether the piece writes keywords in more than one language.
    pub fn mixed(&self) -> bool {
        [self.en, self.pt, self.es]
            .iter()
            .filter(|n| **n > 0)
            .count()
            > 1
    }

    /// The language most of its keywords are written in, if any.
    pub fn main(&self) -> Option<Lang> {
        let best = self.en.max(self.pt).max(self.es);
        if best == 0 {
            None
        } else if self.pt == best {
            Some(Lang::Pt)
        } else if self.es == best {
            Some(Lang::Es)
        } else {
            Some(Lang::En)
        }
    }
}

/// Which languages a piece's keywords are written in.
pub fn languages(src: &str) -> Languages {
    let mut n = Languages::default();
    for (span, kw) in keywords(src) {
        let Some(written) = src.get(span.start..span.end) else {
            continue;
        };
        let written = fold(written);
        // A word counts for a language when that language writes this
        // keyword so; and it counts for no language when another language
        // writes any keyword so too (`tempo` is English for the tempo and
        // Portuguese for the beat).
        let writes = |l: Lang| SPELLINGS.iter().any(|(_, s)| fold(s[index(l)]) == written);
        let hits: Vec<Lang> = [Lang::En, Lang::Pt, Lang::Es]
            .into_iter()
            .filter(|l| spelling(&kw, *l).is_some_and(|s| fold(s) == written) || writes(*l))
            .collect();
        if let [only] = hits[..] {
            match only {
                Lang::En => n.en += 1,
                Lang::Pt => n.pt += 1,
                Lang::Es => n.es += 1,
            }
        }
    }
    n
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_piece_in_three_languages() {
        let pt = "andamento: 100\npadrão groove { hh = cc cc cc cc }\ntoque groove\nno compasso 4: toque groove uma vez";
        let en = translate(pt, Lang::En);
        assert_eq!(
            en,
            "tempo: 100\npattern groove { hh = cc cc cc cc }\nplay groove\nat bar 4: play groove once"
        );
        let es = translate(pt, Lang::Es);
        assert_eq!(
            es,
            "pulso: 100\npatrón groove { hh = cc cc cc cc }\ntoca groove\nen el compás 4: toca groove una vez"
        );
        assert_eq!(translate(&en, Lang::Pt), pt);
        assert_eq!(translate(&es, Lang::Pt), pt);
    }

    #[test]
    fn a_mixed_piece_is_told() {
        let mixed = languages("andamento: 100\npadrão g { hh = c c c c }\nplay g");
        assert!(mixed.mixed(), "{mixed:?}");
        // `tempo:` is Portuguese too.
        let one = languages("tempo: 100\npadrão g { hh = c c c c }\ntoque g");
        assert!(!one.mixed());
        assert_eq!(one.main(), Some(Lang::Pt));
    }

    #[test]
    fn every_keyword_has_its_three_spellings() {
        for (k, s) in SPELLINGS {
            for (w, l) in s.iter().zip([Lang::En, Lang::Pt, Lang::Es]) {
                assert!(!w.is_empty(), "{k} in {l:?}");
            }
        }
    }
}
