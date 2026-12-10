// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Alesson Lucas Oliveira de Queiroz. Terms: LICENSE and NOTICE.md.
// Written from crates/aratu/src/words.rs by crates/aratu/tests/words.rs; do not edit.
// Every keyword and built-in, in English, Portuguese and Spanish, folded
// (lower case, no accents), as the language reads them.
export const WORDS: readonly string[] = [
  "a", "abaixa", "abaixar", "acaso", "acordes", "acrescente", "add", "adicione", "afinacao",
  "afinacion", "agacha", "agachar", "agora", "agrega", "ahora", "al", "alargador", "aleatoria",
  "aleatorio", "all", "anacrusa", "anacruse", "anade", "and", "andamento", "ao", "apaga", "apagado",
  "arp", "arpeggio", "arpegio", "arpejo", "at", "ate", "augment", "aumenta", "aumentar", "azar",
  "back", "baja", "bajando", "bar", "bars", "batida", "beat", "beats", "bpm", "breakdown", "build",
  "by", "cada", "caida", "chance", "chords", "cifra", "cifras", "cinta", "colcheia", "colcheias",
  "com", "compas", "compases", "compasso", "compassos", "con", "corchea", "corcheas", "de",
  "degree", "degrees", "del", "densidad", "densidade", "density", "dentro", "depressa", "deprisa",
  "desce", "descendo", "desde", "desliga", "desligado", "despacio", "devagar", "diminish",
  "diminui", "diminuir", "disminuir", "do", "dos", "down", "drop", "duck", "durante", "e", "each",
  "echo", "eco", "eighth", "eighths", "else", "em", "en", "entra", "estructura", "estrutura",
  "even", "every", "fast", "first", "fita", "for", "fora", "form", "forma", "formant", "formante",
  "formula", "from", "fuera", "gira", "girar", "grado", "grados", "grau", "graus", "groove",
  "hasta", "humaniza", "humanizar", "humanize", "if", "impar", "in", "intensidad", "intensidade",
  "ja", "junte", "key", "last", "lento", "let", "levada", "list", "lista", "loop", "meter",
  "metrica", "mod", "mostrar", "mostre", "motif", "motivo", "muestra", "muestre", "multiband",
  "multibanda", "na", "nao", "no", "not", "now", "o", "octava", "octavas", "octave", "octaves",
  "odd", "off", "oitava", "oitavas", "onda", "or", "ou", "out", "over", "padrao", "par", "para",
  "patron", "pattern", "pela", "pelo", "pickup", "play", "por", "primeira", "primeiro", "primera",
  "primero", "pulso", "quebra", "queda", "quialteras", "quiebre", "random", "rapido", "rasgueado",
  "rasgueo", "repete", "repetindo", "repite", "repitiendo", "ritmo", "rodar", "roll", "rollo",
  "rolo", "rotar", "rotate", "row", "sai", "sale", "se", "sea", "secao", "seccion", "section",
  "seed", "seja", "semente", "semicolcheia", "semicolcheias", "semicorchea", "semicorcheas",
  "semilla", "senao", "serie", "show", "si", "sidechain", "sino", "sixteenth", "sixteenths", "slow",
  "sobe", "sobedesce", "sorteio", "strum", "sube", "subeybaja", "subida", "subiendo", "subindo",
  "tape", "tempo", "tempos", "tercinas", "tiempo", "tiempos", "to", "toca", "tocar", "todas",
  "todo", "todos", "tom", "tonalidad", "tonalidade", "tono", "toque", "transient", "transiente",
  "transitorio", "transponer", "transpor", "transporta", "transpose", "tresillos", "triplets",
  "tube", "tudo", "tuning", "ultima", "ultimo", "up", "updown", "valvula", "velocity", "volta",
  "voltando", "volviendo", "vuelta", "wave", "widener", "y", "ya",
];
// The level from which a word is a keyword, for the words that come after
// notation (crates/aratu/src/level.rs); every other word is level 1.
export const LEVELS: Readonly<Record<string, number>> = {
  "chance": 4, "each": 2, "else": 4, "even": 4, "for": 2, "if": 4, "impar": 4, "let": 2, "mod": 3,
  "mostrar": 2, "mostre": 2, "muestra": 2, "muestre": 2, "nao": 4, "not": 4, "o": 4, "odd": 4,
  "or": 4, "ou": 4, "par": 4, "se": 4, "sea": 2, "seja": 2, "senao": 4, "show": 2, "si": 4,
  "sino": 4,
};
