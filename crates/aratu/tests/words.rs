// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Alesson Lucas Oliveira de Queiroz. Terms: LICENSE and NOTICE.md.
//! The editor lights the language's keywords from the same list the
//! language reads them from: `web/src/words.ts` is written from
//! `crates/aratu/src/words.rs`, and this test fails when it falls behind.
//!
//! `ARATU_WORDS=write cargo test -p aratu --test words` writes it again.

use aratu::words::{BUILTINS, SYNONYMS};
use std::collections::BTreeSet;
use std::path::Path;

fn generated() -> String {
    let mut words = BTreeSet::new();
    for (kw, said) in SYNONYMS.iter().chain(BUILTINS) {
        words.insert(*kw);
        words.extend(said.iter().copied());
    }
    words.insert("mod");
    let mut out = String::from(
        "// SPDX-License-Identifier: AGPL-3.0-or-later\n\
         // Copyright (C) 2026 Alesson Lucas Oliveira de Queiroz. Terms: LICENSE and NOTICE.md.\n\
         // Written from crates/aratu/src/words.rs by crates/aratu/tests/words.rs; do not edit.\n\
         // Every keyword and built-in, in English, Portuguese and Spanish, folded\n\
         // (lower case, no accents), as the language reads them.\n\
         export const WORDS: readonly string[] = [\n",
    );
    let all: Vec<&str> = words.iter().copied().collect();
    let mut line = String::from(" ");
    for w in words {
        let item = format!(" \"{w}\",");
        if line.len() + item.len() > 100 {
            out.push_str(&line);
            out.push('\n');
            line = String::from(" ");
        }
        line.push_str(&item);
    }
    out.push_str(&line);
    out.push_str("\n];\n");
    // The words that are keywords only from a later teaching level.
    out.push_str(
        "// The level from which a word is a keyword, for the words that come after\n\
         // notation (crates/aratu/src/level.rs); every other word is level 1.\n\
         export const LEVELS: Readonly<Record<string, number>> = {\n",
    );
    let mut line = String::from(" ");
    for w in &all {
        let l = aratu::level::word_level(w);
        if l <= 1 {
            continue;
        }
        let item = format!(" \"{w}\": {l},");
        if line.len() + item.len() > 100 {
            out.push_str(&line);
            out.push('\n');
            line = String::from(" ");
        }
        line.push_str(&item);
    }
    out.push_str(&line);
    out.push_str("\n};\n");
    out
}

#[test]
fn the_editor_lights_the_language_words() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../web/src/words.ts");
    let want = generated();
    if std::env::var("ARATU_WORDS").is_ok_and(|v| v == "write") {
        std::fs::write(&path, &want).unwrap();
        return;
    }
    let have = std::fs::read_to_string(&path).unwrap_or_default();
    assert!(
        have == want,
        "web/src/words.ts is behind words.rs: run ARATU_WORDS=write cargo test -p aratu --test words"
    );
}
