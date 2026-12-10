// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Alesson Lucas Oliveira de Queiroz. Terms: LICENSE and NOTICE.md.
//! The keywords of the language in English, Portuguese and Spanish. The
//! English word is the one the code and the messages use; the others stand
//! for it wherever it is expected, so `no compasso 9: toque fill` and
//! `en el compás 9: toca fill` read as `at bar 9: play fill`.

/// A word folded for comparison: lower case, without accents, so
/// `padrão`, `Padrao` and `PADRÃO` are the same word.
pub fn fold(word: &str) -> String {
    word.chars()
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            'ñ' => 'n',
            c => c,
        })
        .collect()
}

/// For each keyword, the Portuguese and Spanish words that stand for it,
/// folded. A word may stand for more than one keyword where they are
/// expected in different places (`compasso:` is the meter, `no compasso 9`
/// the bar; `tempo 3` after a bar number is the beat).
pub const SYNONYMS: &[(&str, &[&str])] = &[
    // The frame of the piece.
    ("meter", &["compasso", "formula", "metrica", "compas"]),
    ("tempo", &["andamento", "pulso", "bpm"]),
    ("key", &["tom", "tonalidade", "tonalidad", "tono"]),
    ("tuning", &["afinacao", "afinacion"]),
    ("pickup", &["anacruse", "anacrusa"]),
    ("seed", &["semente", "semilla"]),
    ("form", &["forma", "estrutura", "estructura"]),
    // When.
    ("at", &["no", "na", "em", "en"]),
    ("bar", &["compasso", "compas"]),
    ("bars", &["compassos", "compases"]),
    ("beat", &["tempo", "tiempo"]),
    ("beats", &["tempos", "tiempos"]),
    ("eighth", &["colcheia", "corchea"]),
    ("eighths", &["colcheias", "corcheas"]),
    ("sixteenth", &["semicolcheia", "semicorchea"]),
    ("sixteenths", &["semicolcheias", "semicorcheas"]),
    ("every", &["cada"]),
    ("first", &["primeiro", "primeira", "primero", "primera"]),
    ("last", &["ultimo", "ultima"]),
    ("now", &["agora", "ahora", "ja", "ya"]),
    ("from", &["de", "do", "dos", "desde", "del"]),
    ("to", &["a", "ao", "ate", "al", "hasta", "para"]),
    ("over", &["em", "en", "durante"]),
    ("back", &["volta", "voltando", "vuelta", "volviendo"]),
    ("loop", &["repete", "repetindo", "repite", "repitiendo"]),
    // What plays.
    ("play", &["toque", "toca", "tocar"]),
    (
        "add",
        &["adicione", "acrescente", "junte", "anade", "agrega"],
    ),
    ("pattern", &["padrao", "patron"]),
    ("section", &["secao", "seccion"]),
    ("motif", &["motivo"]),
    ("row", &["serie"]),
    ("list", &["lista"]),
    ("octave", &["oitava", "octava"]),
    ("all", &["todos", "todas", "tudo", "todo"]),
    (
        "random",
        &["acaso", "aleatorio", "aleatoria", "sorteio", "azar"],
    ),
    ("out", &["fora", "sai", "sale", "fuera"]),
    ("in", &["dentro", "entra"]),
    ("humanize", &["humanizar", "humaniza"]),
    // Lines that read their own symbols.
    ("chords", &["acordes", "cifra", "cifras"]),
    ("strum", &["batida", "rasgueo", "rasgueado"]),
    ("arp", &["arpejo", "arpegio", "arpeggio"]),
    // The arpeggiator's way and steps.
    ("up", &["sobe", "subindo", "sube", "subiendo"]),
    ("down", &["desce", "descendo", "baja", "bajando"]),
    ("updown", &["sobedesce", "subeybaja"]),
    ("and", &["e", "y"]),
    ("triplets", &["tercinas", "quialteras", "tresillos"]),
    ("octaves", &["oitavas", "octavas"]),
    // Making room for another part: the producers' word, `sidechain`, is
    // the same in every language.
    (
        "duck",
        &["abaixa", "abaixar", "agacha", "agachar", "sidechain"],
    ),
    ("by", &["com", "pelo", "pela", "por", "con"]),
    // Transformations.
    ("rotate", &["girar", "gira", "rotar", "rodar"]),
    ("density", &["densidade", "densidad"]),
    ("velocity", &["intensidade", "intensidad"]),
    ("transpose", &["transpor", "transponer", "transporta"]),
    ("augment", &["aumentar", "aumenta"]),
    ("diminish", &["diminuir", "diminui", "disminuir"]),
    ("breakdown", &["quebra", "quiebre"]),
    // Effects.
    ("tube", &["valvula"]),
    ("formant", &["formante"]),
    ("tape", &["fita", "cinta"]),
    ("transient", &["transiente", "transitorio"]),
    ("multiband", &["multibanda"]),
    ("widener", &["alargador"]),
    // Drawings under a line.
    ("wave", &["onda"]),
    ("roll", &["rolo", "rollo"]),
    ("drop", &["queda", "caida"]),
    ("build", &["subida"]),
    ("groove", &["levada", "ritmo"]),
    ("off", &["desliga", "desligado", "apagado", "apaga"]),
    ("fast", &["rapido", "depressa", "deprisa"]),
    ("slow", &["lento", "devagar", "despacio"]),
    ("echo", &["eco"]),
    // Values and what moves notes by them.
    ("let", &["seja", "sea"]),
    ("degrees", &["graus", "grados"]),
    ("degree", &["grau", "grado"]),
    // Counted loops (phase 2): `para i de 1 a 4`, `for i in 1 to 4`,
    // `para cada x em [..]`, `for each x in [..]`.
    ("for", &["para"]),
    ("each", &["cada"]),
    // Conditions (phase 3): `se volta == 4:`, `si vuelta == 4:`,
    // `se acaso 50% e não par(volta):`.
    ("if", &["se", "si"]),
    ("else", &["senao", "sino"]),
    ("or", &["ou", "o"]),
    ("not", &["nao", "no"]),
    ("chance", &["acaso", "azar"]),
    ("even", &["par"]),
    ("odd", &["impar"]),
    // Seeing a value while the piece plays (phase 4): `mostrar passo`,
    // `muestra paso`, `show step`.
    ("show", &["mostrar", "mostre", "muestra", "muestre"]),
];

/// The words for "in" in `for each x in [..]`: a list's member, not the
/// `in` that brings a part back (`piano: in`).
pub const MEMBER: &[&str] = &["in", "em", "en"];

/// Where the parser expects keywords, and which ones. A word may stand for
/// two keywords only where no place expects both, so no statement can mean
/// two things; `tests` below checks every place. A `builtin:` entry is a
/// word of [`BUILTINS`], `member` one of [`MEMBER`].
pub const CONTEXTS: &[(&str, &[&str])] = &[
    (
        "the start of a statement",
        &[
            "let",
            "play",
            "add",
            "tempo",
            "meter",
            "key",
            "tuning",
            "pickup",
            "seed",
            "form",
            "pattern",
            "section",
            "motif",
            "row",
            "list",
            "at",
            "from",
            "every",
            "now",
            "breakdown",
            "drop",
            "build",
            "groove",
            "humanize",
            "for",
            "chords",
            "strum",
            "arp",
            "if",
            "else",
            "show",
        ],
    ),
    (
        "a condition",
        &[
            "and",
            "or",
            "not",
            "chance",
            "even",
            "odd",
            "builtin:bar",
            "builtin:loop",
            "builtin:beat",
            "builtin:section",
        ],
    ),
    ("after a condition's branch", &["else"]),
    ("after `at`", &["bar"]),
    ("after a bar number", &["beat", "beats"]),
    ("a range of bars", &["bar", "bars", "to"]),
    ("after `every N`", &["bar", "bars", "beat", "beats"]),
    ("after `every N bars,`", &["first", "last"]),
    (
        "a length",
        &[
            "bar",
            "bars",
            "beat",
            "beats",
            "eighth",
            "eighths",
            "sixteenth",
            "sixteenths",
        ],
    ),
    ("the tail of a motion", &["over", "back", "loop"]),
    (
        "a command to a part",
        &["out", "in", "duck", "humanize", "all"],
    ),
    ("after `duck`", &["by"]),
    ("after `solo`", &["off", "all"]),
    (
        "an arpeggiator",
        &[
            "up",
            "down",
            "updown",
            "random",
            "and",
            "triplets",
            "octaves",
            "octave",
            "eighth",
            "eighths",
            "sixteenth",
            "sixteenths",
            "beat",
            "beats",
        ],
    ),
    ("a list's pick", &["all", "random"]),
    (
        "after a dot",
        &[
            "rotate",
            "density",
            "velocity",
            "transpose",
            "augment",
            "diminish",
            "fast",
            "slow",
            "echo",
            "wave",
            "roll",
        ],
    ),
    ("after a row", &["octave"]),
    (
        "an expression",
        &[
            "builtin:bar",
            "builtin:loop",
            "builtin:beat",
            "builtin:section",
        ],
    ),
    (
        "after a value in an expression",
        &[
            "bar",
            "bars",
            "beat",
            "beats",
            "eighth",
            "eighths",
            "sixteenth",
            "sixteenths",
            "degrees",
            "degree",
        ],
    ),
    ("after `for`", &["each"]),
    ("after a loop's name", &["from", "member"]),
    ("after a loop's first bound", &["to"]),
];

/// Whether `word` stands for the keyword `kw` of [`CONTEXTS`].
pub fn means(word: &str, kw: &str) -> bool {
    if let Some(b) = kw.strip_prefix("builtin:") {
        return builtin(word) == Some(b);
    }
    if kw == "member" {
        return MEMBER.contains(&fold(word).as_str());
    }
    is(word, kw)
}

/// Every word that stands for two keywords expected in one place: (place,
/// word, the keywords).
pub fn collisions() -> Vec<(&'static str, String, Vec<&'static str>)> {
    let mut words: Vec<&str> = MEMBER.to_vec();
    for (k, said) in SYNONYMS.iter().chain(BUILTINS) {
        words.push(k);
        words.extend(said.iter().copied());
    }
    words.sort_unstable();
    words.dedup();
    let mut out = Vec::new();
    for (place, kws) in CONTEXTS {
        for w in &words {
            let meant: Vec<&str> = kws.iter().copied().filter(|k| means(w, k)).collect();
            if meant.len() > 1 {
                out.push((*place, w.to_string(), meant));
            }
        }
    }
    out
}

/// The collisions known and left as they are until the owner decides.
/// None today: `levada` is only the ready-made groove since 9 December.
pub const KNOWN_COLLISIONS: &[(&str, &str)] = &[];

/// The values a piece may read in an expression, which change as it plays:
/// the bar, which time round, the beat of the bar, the section. Read only
/// where an expression is, so `tempo` there is the beat, while `tempo:` at
/// the start of a statement stays the tempo.
pub const BUILTINS: &[(&str, &[&str])] = &[
    ("bar", &["compasso", "compas"]),
    ("loop", &["volta", "vuelta"]),
    ("beat", &["tempo", "tiempo"]),
    ("section", &["secao", "seccion"]),
];

/// The built-in a word names in an expression, if any.
pub fn builtin(word: &str) -> Option<&'static str> {
    let w = fold(word);
    BUILTINS
        .iter()
        .find(|(k, said)| *k == w || said.iter().any(|s| *s == w))
        .map(|(k, _)| *k)
}

/// Whether a word is a keyword or a built-in in any of the three
/// languages, or the word `mod`: a name a value may not take.
pub fn is_any_keyword(word: &str) -> bool {
    let w = fold(word);
    w == "mod"
        || builtin(&w).is_some()
        || SYNONYMS
            .iter()
            .any(|(k, said)| *k == w || said.iter().any(|s| *s == w))
}

/// Whether `word` is the keyword `kw` in any of the three languages.
pub fn is(word: &str, kw: &str) -> bool {
    let w = fold(word);
    w == kw
        || SYNONYMS
            .iter()
            .any(|(k, said)| *k == kw && said.iter().any(|s| *s == w))
}

/// Which of the keywords `kws` the word is, if any.
pub fn which<'a>(word: &str, kws: &[&'a str]) -> Option<&'a str> {
    kws.iter().copied().find(|kw| is(word, kw))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// No word may mean two keywords where both are possible, in any of
    /// the three languages, beyond the known ones waiting for a decision.
    #[test]
    fn no_word_means_two_things_in_one_place() {
        let found = collisions();
        let new: Vec<_> = found
            .iter()
            .filter(|(place, w, _)| !KNOWN_COLLISIONS.contains(&(place, w.as_str())))
            .collect();
        assert!(
            new.is_empty(),
            "a word means two keywords in one place: {new:?}"
        );
        // The known ones are still there: when one is resolved, take it
        // off the list.
        for (place, w) in KNOWN_COLLISIONS {
            assert!(
                found.iter().any(|(p, f, _)| p == place && f == w),
                "{w} no longer collides at {place}"
            );
        }
        // Words with two meanings in different places pass: `volta` is
        // `back` in a motion and the round in an expression.
        assert!(is("volta", "back") && builtin("volta") == Some("loop"));
    }

    #[test]
    fn three_languages_one_keyword() {
        assert!(is("Padrão", "pattern"));
        assert!(is("PATRÓN", "pattern"));
        assert!(is("compasso", "bar"));
        assert!(is("compasso", "meter"));
        assert!(is("Pulso", "tempo"));
        assert!(!is("tempo", "bar"));
        assert_eq!(which("toca", &["play", "add"]), Some("play"));
        assert_eq!(which("melodia", &["play", "add"]), None);
        assert_eq!(builtin("Volta"), Some("loop"));
        assert_eq!(builtin("compás"), Some("bar"));
        assert_eq!(builtin("tempo"), Some("beat"));
        assert_eq!(builtin("seção"), Some("section"));
        assert!(is("seja", "let") && is("sea", "let"));
        assert!(is_any_keyword("toque") && is_any_keyword("mod") && !is_any_keyword("raiz"));
        // Every synonym is folded already, or it could never match.
        for s in MEMBER {
            assert_eq!(fold(s), *s, "{s}");
        }
        for (_, said) in SYNONYMS.iter().chain(BUILTINS) {
            for s in *said {
                assert_eq!(fold(s), *s, "{s}");
            }
        }
    }
}
