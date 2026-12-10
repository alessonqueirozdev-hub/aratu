// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Alesson Lucas Oliveira de Queiroz. Terms: LICENSE and NOTICE.md.
//! Reading statements: the frame of the piece, lines, parameters, scheduled
//! changes and live commands.

use crate::ast::*;
use crate::diag::{Defined, Diagnostic, Message, Thing};
use crate::lex::{Block, Cursor, Line, Node, layout};
use crate::motifs::{self, Library, Source};
use crate::music::parse_music_with;
use crate::ratio::Ratio;
use crate::span::Span;
use crate::theory::{Dyn, Key, Meter};
use std::collections::HashMap;

/// Line names read as drum lines wherever they are written.
pub const DRUM_LINES: &[&str] = &[
    "hh",
    "oh",
    "bd",
    "sd",
    "rd",
    "cr",
    "cy",
    "rim",
    "cp",
    "tom",
    "perc",
    "kick",
    "snare",
    "hat",
    "hihat",
    "ride",
    "crash",
    "clap",
    "ht",
    "mt",
    "lt",
    "ft",
    "toms",
    "floor",
    "stick",
    // Portuguese
    "chimbal",
    "bumbo",
    "caixa",
    "prato",
    "pratos",
    "condução",
    "conducao",
    "ataque",
    "aro",
    "tons",
    "palma",
    "palmas",
    // Spanish
    "charles",
    "bombo",
    "caja",
    "platillo",
    "platillos",
];

/// Parts whose lines are all drum lines.
pub const DRUM_PARTS: &[&str] = &["drums", "drum", "kit", "bateria", "batería"];

/// Reads a whole piece.
pub fn parse(src: &str) -> (Ast, Vec<Diagnostic>) {
    let mut diags = Vec::new();
    let nodes = layout(src, &mut diags);
    // Motifs, rows, lists and the key first, so a line may use a motif
    // defined below it.
    let mut lib = Library::default();
    collect(&nodes, &mut lib, None);
    lib.motif_cycles = motif_cycles(&lib);
    let mut p = Parser {
        stmts: Vec::new(),
        diags,
        lib,
        groups: Vec::new(),
        defined: Vec::new(),
        knobs: Vec::new(),
        templates: templates(&nodes),
        instances: Vec::new(),
        rounds: 0,
        in_loop: 0,
        conds: Vec::new(),
        said: Vec::new(),
    };
    p.nodes(&nodes, &Scope::Top, None);
    let mut lists: Vec<(String, usize)> = p
        .lib
        .lists
        .iter()
        .map(|(n, items)| (n.clone(), items.len()))
        .collect();
    lists.sort();
    let mut rows: Vec<(String, Vec<i32>)> = p
        .lib
        .rows
        .iter()
        .map(|(n, r)| (n.clone(), r.clone()))
        .collect();
    rows.sort();
    (
        Ast {
            stmts: p.stmts,
            lists,
            rows,
            values: p.knobs,
            said: {
                let mut s = p.said;
                s.sort_by_key(|(sp, _)| (sp.start, sp.end));
                s.dedup_by_key(|(sp, _)| sp.start);
                s
            },
        },
        p.diags,
    )
}

/// `motif` and `row` lines, `list` blocks, values, the first `key:`, and
/// the names of parts, lines, patterns and sections, wherever they are
/// written.
fn collect(nodes: &[Node], lib: &mut Library, scope: Option<usize>) {
    for node in nodes {
        match node {
            Node::Line(l) => {
                let mut c = Cursor::new(*l);
                if let Some((name, value)) = let_parts(&mut c) {
                    if let Ok(Some(e)) = value.map(|mut v| crate::expr::parse(&mut v).ok()) {
                        lib.values.entry(name.to_string()).or_insert((e, scope));
                    }
                    continue;
                }
                let mut c = Cursor::new(*l);
                if let (Some((n, _)), true) = (c.name(), c.eat("=")) {
                    let rest = c.rest().text;
                    let looks_numeric = rest.starts_with(|x: char| {
                        x.is_ascii_digit() || x == '-' || x == '+' || x == '('
                    });
                    if !rest.is_empty() && !looks_numeric {
                        lib.taken
                            .entry(n.to_string())
                            .or_insert(crate::diag::Used::Line);
                    } else if looks_numeric {
                        lib.params_written.push(n.to_string());
                    }
                }
                let mut c = Cursor::new(*l);
                if let Some((kw, name, params, music)) = definition(&mut c) {
                    if !params.is_empty() {
                        lib.motif_params
                            .entry(name.to_string())
                            .or_insert(params.iter().map(|(p, _)| p.to_string()).collect());
                    }
                    let source = Source {
                        text: music.text.to_string(),
                        base: music.span.start,
                    };
                    if kw == "motif" {
                        lib.motifs.entry(name.to_string()).or_insert(source);
                    } else {
                        let (pitches, _, _) = motifs::read_row(music.text);
                        lib.rows.entry(name.to_string()).or_insert(pitches);
                    }
                } else if lib.key.is_none() {
                    let mut c = Cursor::new(*l);
                    if c.keyword("key") && c.eat(":") {
                        lib.key = Key::parse(c.rest().text);
                    }
                }
            }
            Node::Block(b) => {
                let mut c = Cursor::new(b.header);
                if c.keyword("list") {
                    if let Some((n, _)) = c.name() {
                        let items = b
                            .body
                            .iter()
                            .filter_map(|n| match n {
                                Node::Line(l) => Some(Source {
                                    text: l.text.to_string(),
                                    base: l.span.start,
                                }),
                                Node::Block(_) => None,
                            })
                            .collect();
                        lib.lists.entry(n.to_string()).or_insert(items);
                    }
                } else {
                    let mut h = Cursor::new(b.header);
                    let first = h.name();
                    let second = h.name();
                    match (first, second) {
                        // A loop's header names no pattern or part.
                        (Some((k, _)), _) if crate::words::is(k, "for") => {}
                        (Some((k, _)), Some((n, _))) => {
                            let used = if crate::words::is(k, "section") {
                                crate::diag::Used::Section
                            } else {
                                crate::diag::Used::Pattern
                            };
                            lib.taken.entry(n.to_string()).or_insert(used);
                        }
                        (Some((n, _)), None) => {
                            lib.taken
                                .entry(n.to_string())
                                .or_insert(crate::diag::Used::Part);
                        }
                        _ => {}
                    }
                    collect(&b.body, lib, Some(b.span.start));
                }
            }
        }
    }
}

/// `seja raiz = lá2`: the name and a cursor on what follows `=`, or the
/// mistake in how it starts. A line merely called `seja` (`seja = | … |`)
/// is not one.
#[allow(clippy::type_complexity)]
fn let_parts<'a>(c: &mut Cursor<'a>) -> Option<(&'a str, Result<Cursor<'a>, Fail>)> {
    let save = c.clone();
    let start = c.offset();
    if !c.keyword("let") || c.looking_at("=") {
        *c = save;
        return None;
    }
    if c.at_end() {
        return Some(("", Err((Span::new(start, c.offset()), Message::LetNoName))));
    }
    let Some((path, ps)) = c.path() else {
        let r = c.rest();
        return Some(("", Err((r.span, Message::LetNoName))));
    };
    if path.len() > 1 {
        return Some((
            "",
            Err((
                ps,
                Message::LetDotted {
                    path: path.join("."),
                },
            )),
        ));
    }
    let name = path[0];
    if !c.eat("=") {
        return Some((
            name,
            Err((
                Span::new(start, c.offset()),
                Message::LetNoEquals {
                    name: name.to_string(),
                },
            )),
        ));
    }
    if c.at_end() {
        return Some((
            name,
            Err((
                Span::new(start, c.offset()),
                Message::LetEmpty {
                    name: name.to_string(),
                },
            )),
        ));
    }
    Some((name, Ok(c.clone())))
}

/// `motif riff = …`, `motif subida(n) = …` or `row serie = …`: the
/// keyword, the name, its parameters and what follows `=`. A line merely
/// called `row` is not one.
type Definition<'a> = (&'static str, &'a str, Vec<(&'a str, Span)>, Line<'a>);

fn definition<'a>(c: &mut Cursor<'a>) -> Option<Definition<'a>> {
    let save = c.clone();
    let kw = if c.keyword("motif") {
        "motif"
    } else if c.keyword("row") {
        "row"
    } else {
        return None;
    };
    let Some((n, _)) = c.name() else {
        *c = save;
        return None;
    };
    let mut params = Vec::new();
    if kw == "motif" && c.peek_here() == Some('(') {
        c.eat("(");
        while let Some((p, ps)) = c.name() {
            params.push((p, ps));
            if !c.eat(",") {
                break;
            }
        }
        if !c.eat(")") {
            *c = save;
            return None;
        }
    }
    if c.eat("=") {
        Some((kw, n, params, c.rest()))
    } else {
        *c = save;
        None
    }
}

/// Whether a block's header is `senão`/`else`/`sino` alone.
fn is_else(header: &str) -> bool {
    let h = header.trim();
    !h.contains(char::is_whitespace) && crate::words::is(h, "else")
}

/// Splits a condition's statement at its `senão:` (`else:`, `sino:`), when
/// it has one, with where the `senão` is written.
#[allow(clippy::type_complexity)]
fn split_else(rest: Line<'_>) -> (Line<'_>, Option<(Line<'_>, Span)>) {
    let text = rest.text;
    let mut at = 0;
    for word in text.split_whitespace() {
        let i = text[at..].find(word).map_or(at, |i| at + i);
        at = i + word.len();
        if let Some(w) = word.strip_suffix(':') {
            if crate::words::is(w, "else") {
                let then = text[..i].trim_end();
                let other = text[at..].trim_start();
                let other_at = rest.span.start + (text.len() - other.len());
                let said = Span::new(rest.span.start + i, rest.span.start + i + w.len());
                return (
                    Line {
                        text: then,
                        span: Span::new(rest.span.start, rest.span.start + then.len()),
                    },
                    Some((
                        Line {
                            text: other,
                            span: Span::new(other_at, other_at + other.len()),
                        },
                        said,
                    )),
                );
            }
        }
    }
    (rest, None)
}

/// The patterns with parameters, wherever they are written, by name.
fn templates<'a>(nodes: &[Node<'a>]) -> HashMap<String, (Vec<String>, Block<'a>)> {
    let mut out = HashMap::new();
    for node in nodes {
        let Node::Block(b) = node else {
            continue;
        };
        let mut c = Cursor::new(b.header);
        if let (true, Some((n, _)), Some('(')) = (c.keyword("pattern"), c.name(), c.peek_here()) {
            let open = b.header.text.find('(').unwrap_or(0);
            let params = b.header.text[open + 1..]
                .trim_end_matches(')')
                .split(',')
                .map(str::trim)
                .filter(|p| !p.is_empty())
                .map(String::from)
                .collect();
            out.entry(n.to_string()).or_insert((params, b.clone()));
        } else {
            for (k, v) in templates(&b.body) {
                out.entry(k).or_insert(v);
            }
        }
    }
    out
}

/// The motifs that reach themselves, each with its circle written out.
fn motif_cycles(lib: &Library) -> HashMap<String, String> {
    let uses = |text: &str| -> Vec<String> {
        text.split(|c: char| !(c.is_alphanumeric() || c == '_'))
            .filter(|w| lib.motifs.contains_key(*w))
            .map(String::from)
            .collect()
    };
    let mut out = HashMap::new();
    let mut names: Vec<&String> = lib.motifs.keys().collect();
    names.sort();
    for start in names {
        // Depth first, as far as the motifs go; the first way back to the
        // start is the circle told.
        let mut stack = vec![(start.clone(), vec![start.clone()])];
        let mut seen = Vec::new();
        while let Some((at, path)) = stack.pop() {
            for next in uses(&lib.motifs[&at].text) {
                if &next == start {
                    let mut circle = path.clone();
                    circle.push(next);
                    out.insert(start.clone(), circle.join(" → "));
                    stack.clear();
                    break;
                }
                if !seen.contains(&next) && path.len() < 64 {
                    seen.push(next.clone());
                    let mut p = path.clone();
                    p.push(next.clone());
                    stack.push((next, p));
                }
            }
        }
    }
    out
}

struct Parser<'a> {
    stmts: Vec<Stmt>,
    diags: Vec<Diagnostic>,
    lib: Library,
    /// The patterns and sections met so far, so that a second block with
    /// the same name is told instead of merged in silence.
    groups: Vec<(bool, String)>,
    /// The values met so far, so that a second one is told.
    defined: Vec<String>,
    /// The numbers written as values, for their knobs.
    knobs: Vec<crate::ast::ValueKnob>,
    /// Patterns with parameters (`pattern virada(forca) { … }`), read only
    /// when called, once for each set of arguments.
    templates: HashMap<String, (Vec<String>, Block<'a>)>,
    /// The patterns made from them so far: `virada(0.8)`.
    instances: Vec<String>,
    /// The rounds of every loop of statements so far, and how deep in
    /// loops the parser is.
    rounds: usize,
    in_loop: usize,
    /// The conditions the statements being read hold under (`se …`).
    conds: Vec<crate::cond::Cond>,
    /// Every keyword read, where it is written (`Cursor::said`).
    said: Vec<(Span, String)>,
}

/// Whether a name is spelt like a note (`e`, `sol`, `sib`, `dó4`, `bb`),
/// so that a motif, row or list called that would hide the note.
pub fn spelt_like_a_note(name: &str) -> bool {
    let Some((_, _, len)) = crate::theory::note_name(name) else {
        return false;
    };
    let (_, alen) = crate::theory::accidentals(&name[len..]);
    let rest = &name[len + alen..];
    rest.len() <= 2 && rest.bytes().all(|b| b.is_ascii_digit())
}

/// What a parse step can fail with: a message at a place.
type Fail = (Span, Message);

fn expected(c: &mut Cursor, what: Thing, after: &str) -> Fail {
    let at = c.offset();
    let rest = c.rest();
    let span = if rest.text.is_empty() {
        Span::new(at.saturating_sub(1), at)
    } else {
        rest.span
    };
    (
        span,
        Message::Expected {
            what,
            after: after.to_string(),
        },
    )
}

fn name(text: &str, span: Span) -> Name {
    Name {
        text: text.to_string(),
        span,
    }
}

impl<'a> Parser<'a> {
    fn nodes(&mut self, nodes: &[Node<'a>], scope: &Scope, part: Option<&Name>) {
        // The condition of the `se { }` block just read, for a `senão { }`
        // right after it.
        let mut last_if: Option<crate::cond::Cond> = None;
        for node in nodes {
            match node {
                Node::Line(l) => {
                    last_if = None;
                    self.line(*l, scope, part);
                }
                Node::Block(b) if is_else(b.header.text) => match last_if.take() {
                    Some(c) => {
                        self.said.push((b.header.span, "else".into()));
                        self.conds.push(c.negate());
                        self.lib.active.push(b.span.start);
                        self.nodes(&b.body, scope, part);
                        self.lib.active.pop();
                        self.conds.pop();
                    }
                    None => self
                        .diags
                        .push(Diagnostic::error(b.header.span, Message::ElseWithoutIf)),
                },
                Node::Block(b) => last_if = self.block(b, scope, part),
            }
        }
    }

    /// Keeps the keywords a cursor read.
    fn hear(&mut self, c: &Cursor) {
        self.said.extend(c.said.iter().cloned());
    }

    /// A condition after `se`/`if`/`si`, up to its `:` or `{`, checked.
    fn condition(&mut self, c: &mut Cursor) -> Option<crate::cond::Cond> {
        let start = c.offset();
        let text: String = c
            .clone()
            .rest()
            .text
            .split(':')
            .next()
            .unwrap_or("")
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        let key = crate::cond::key(&text);
        let cond = match crate::cond::parse(c, &self.lib, key) {
            Ok(cond) => cond,
            Err((s, m)) => {
                self.diags.push(Diagnostic::error(s, m));
                return None;
            }
        };
        // At the start of a statement there is no round and no beat.
        for (b, s) in cond.builtins() {
            let m = match b {
                crate::expr::Builtin::Loop => Message::LoopWithoutRound,
                crate::expr::Builtin::Beat => Message::BeatOutsideBar,
                _ => continue,
            };
            self.diags.push(Diagnostic::error(s, m));
            return None;
        }
        if let Err((s, m)) = crate::cond::check(&cond, &self.lib) {
            self.diags.push(Diagnostic::error(s, m));
            return None;
        }
        let _ = start;
        Some(cond)
    }

    fn block(
        &mut self,
        b: &Block<'a>,
        scope: &Scope,
        part: Option<&Name>,
    ) -> Option<crate::cond::Cond> {
        // `se volta == 4 { … }`: the block's statements under the condition.
        let mut c = Cursor::new(b.header);
        if c.keyword("if") {
            let cond = self.condition(&mut c)?;
            self.hear(&c);
            if !c.at_end() {
                let r = c.rest();
                self.diags.push(Diagnostic::error(
                    r.span,
                    Message::Unexpected {
                        text: r.text.to_string(),
                    },
                ));
                return None;
            }
            self.conds.push(cond.clone());
            self.lib.active.push(b.span.start);
            self.nodes(&b.body, scope, part);
            self.lib.active.pop();
            self.conds.pop();
            return Some(cond);
        }
        // The values written in the block are seen only inside it.
        self.lib.active.push(b.span.start);
        // `para i de 1 a 4 { … }`: the block's statements, once a round.
        let mut c = Cursor::new(b.header);
        if c.keyword("for") {
            if let Some(h) = self.loop_header(&mut c, b.header.span) {
                self.hear(&c);
                if !c.at_end() {
                    let r = c.rest();
                    self.diags.push(Diagnostic::error(
                        r.span,
                        Message::Unexpected {
                            text: r.text.to_string(),
                        },
                    ));
                } else {
                    let body = b.body.clone();
                    self.rounds_of(&h, &mut |p: &mut Parser<'a>| p.nodes(&body, scope, part));
                }
            }
            self.lib.active.pop();
            return None;
        }
        self.block_in(b, scope, part);
        self.lib.active.pop();
        None
    }

    /// A loop's header, after its `para`/`for`, told when wrong.
    fn loop_header(&mut self, c: &mut Cursor, whole: Span) -> Option<crate::loops::Header> {
        match crate::loops::header(c, &self.lib, crate::loops::MAX_ROUNDS) {
            Ok(h) => {
                if !crate::loops::good_name(&h.name, &self.lib) {
                    self.diags.push(Diagnostic::error(
                        h.span,
                        Message::BadParam { name: h.name },
                    ));
                    return None;
                }
                self.rounds += h.values.len();
                if self.rounds > crate::loops::MAX_TOTAL {
                    self.diags.push(Diagnostic::error(
                        whole,
                        Message::LoopsTooLong {
                            most: crate::loops::MAX_TOTAL,
                        },
                    ));
                    return None;
                }
                Some(h)
            }
            Err((s, m)) => {
                self.diags.push(Diagnostic::error(s, m));
                None
            }
        }
    }

    /// Does `body` once for each of the loop's values, its name bound to
    /// the value.
    fn rounds_of(&mut self, h: &crate::loops::Header, body: &mut dyn FnMut(&mut Parser<'a>)) {
        let scope = usize::MAX - 4096 - self.in_loop;
        self.lib.active.push(scope);
        self.in_loop += 1;
        for (v, s) in &h.values {
            self.lib
                .values
                .insert(h.name.clone(), (crate::expr::as_expr(*v, *s), Some(scope)));
            body(self);
        }
        self.lib.values.remove(&h.name);
        self.in_loop -= 1;
        self.lib.active.pop();
    }

    fn block_in(&mut self, b: &Block<'a>, scope: &Scope, part: Option<&Name>) {
        let mut c = Cursor::new(b.header);
        let (first, fspan) = c.name().expect("block headers are names");
        let second = c.name();
        let kind = crate::words::which(first, &["pattern", "section", "list"]).unwrap_or("");
        if !kind.is_empty() && second.is_some() {
            self.said.push((fspan, kind.to_string()));
        }
        // `pattern virada(forca) { … }`: read when it is called.
        if c.peek_here() == Some('(') {
            if kind != "pattern" {
                self.diags
                    .push(Diagnostic::error(b.header.span, Message::UnknownLine));
                return;
            }
            if let Some((n, ns)) = second {
                crate::level::saw(b.header.span, crate::level::Feature::Parameters);
                let params: Vec<&str> = b.header.text[b.header.text.find('(').unwrap_or(0) + 1..]
                    .trim_end_matches(')')
                    .split(',')
                    .map(str::trim)
                    .filter(|p| !p.is_empty())
                    .collect();
                for (i, p) in params.iter().enumerate() {
                    let bad = spelt_like_a_note(p)
                        || Dyn::parse(p).is_some()
                        || crate::words::is_any_keyword(p)
                        || self.lib.values.contains_key(*p)
                        || params[..i].contains(p);
                    if bad {
                        self.diags.push(Diagnostic::error(
                            b.header.span,
                            Message::BadParam {
                                name: p.to_string(),
                            },
                        ));
                    }
                }
                let key = (false, n.to_string());
                if self.groups.contains(&key) {
                    self.diags.push(Diagnostic::error(
                        ns,
                        Message::DuplicateGroup {
                            name: n.to_string(),
                            section: false,
                        },
                    ));
                }
                self.groups.push(key);
            }
            return;
        }
        // `pattern groove { … }` twice: two blocks would be merged into one
        // pattern without a word.
        if let ("pattern" | "section", Some((n, ns))) = (kind, second) {
            let key = (kind == "section", n.to_string());
            if self.groups.contains(&key) {
                self.diags.push(Diagnostic::error(
                    ns,
                    Message::DuplicateGroup {
                        name: n.to_string(),
                        section: key.0,
                    },
                ));
                return;
            }
            self.groups.push(key);
        }
        if let ("list", Some((n, ns))) = (kind, second) {
            if spelt_like_a_note(n) {
                self.diags.push(Diagnostic::error(
                    ns,
                    Message::DefinitionLikeANote {
                        name: n.to_string(),
                        what: Defined::List,
                    },
                ));
            }
        }
        match (kind, second) {
            ("pattern", Some((n, _))) => self.nodes(&b.body, &Scope::Pattern(n.to_string()), None),
            ("section", Some((n, _))) => self.nodes(&b.body, &Scope::Section(n.to_string()), None),
            ("list", Some(_)) => {
                // One melody per line; its mistakes are told here.
                for node in &b.body {
                    match node {
                        Node::Line(l) => {
                            crate::music::music_of(
                                &self.lib,
                                &mut self.diags,
                                l.text,
                                l.span.start,
                                LineKind::Pitched,
                            );
                        }
                        Node::Block(inner) => self
                            .diags
                            .push(Diagnostic::error(inner.header.span, Message::UnknownLine)),
                    }
                }
            }
            (_, None) => {
                if part.is_some() {
                    // A block inside a part block: read its lines as part of it.
                    self.nodes(&b.body, scope, part);
                } else {
                    self.nodes(&b.body, scope, Some(&name(first, fspan)));
                }
            }
            (_, Some(_)) => {
                let message = match crate::suggest::closest(first, ["pattern", "section", "list"]) {
                    Some(s) => Message::UnknownWord {
                        word: first.to_string(),
                        suggestion: s.to_string(),
                    },
                    None => Message::UnknownLine,
                };
                self.diags.push(Diagnostic::error(b.header.span, message));
            }
        }
    }

    fn line(&mut self, line: Line<'a>, scope: &Scope, part: Option<&Name>) {
        // `se volta == 4: toque virada senão: toque base`: the statement
        // after `:` under the condition, and the one after `senão:` under
        // its opposite. Not `se = | … |` nor `se: out`.
        let mut c = Cursor::new(line);
        if c.keyword("if") && !c.looking_at("=") && !c.looking_at(":") && !c.looking_at(".") {
            if c.at_end() {
                self.diags
                    .push(Diagnostic::error(line.span, Message::NotACondition));
                return;
            }
            let Some(cond) = self.condition(&mut c) else {
                return;
            };
            if !c.eat(":") {
                self.diags.push(Diagnostic::error(
                    c.clone().rest().span,
                    Message::NotACondition,
                ));
                return;
            }
            self.hear(&c);
            let rest = c.rest();
            let (then, otherwise) = split_else(rest);
            let otherwise = otherwise.map(|(o, said)| {
                self.said.push((said, "else".into()));
                o
            });
            if then.text.is_empty() {
                self.diags
                    .push(Diagnostic::error(line.span, Message::IfEmpty));
                return;
            }
            self.conds.push(cond.clone());
            self.line(then, scope, part);
            self.conds.pop();
            if let Some(o) = otherwise {
                if o.text.is_empty() {
                    self.diags
                        .push(Diagnostic::error(line.span, Message::IfEmpty));
                    return;
                }
                self.conds.push(cond.negate());
                self.line(o, scope, part);
                self.conds.pop();
            }
            return;
        }
        // `senão: …` alone: no `se` before it.
        let mut c = Cursor::new(line);
        if c.keyword("else") && (c.eat(":") || c.looking_at("{")) {
            self.diags
                .push(Diagnostic::error(line.span, Message::ElseWithoutIf));
            return;
        }
        // `para i de 1 a 4: no compasso i * 4: toque virada`: the statement
        // after `:`, once a round. Not `para = | … |` nor `para: out`.
        let mut c = Cursor::new(line);
        if c.keyword("for") && !c.looking_at("=") && !c.looking_at(":") && !c.at_end() {
            if let Some(h) = self.loop_header(&mut c, line.span) {
                if !c.eat(":") {
                    self.diags
                        .push(Diagnostic::error(c.clone().rest().span, Message::LoopShape));
                    return;
                }
                self.hear(&c);
                let rest = c.rest();
                if rest.text.is_empty() {
                    self.diags
                        .push(Diagnostic::error(line.span, Message::LoopEmpty));
                    return;
                }
                self.rounds_of(&h, &mut |p: &mut Parser<'a>| p.line(rest, scope, part));
            }
            return;
        }
        let mut c = Cursor::new(line);
        if let Some((name, value)) = let_parts(&mut c) {
            match value {
                Ok(mut v) => {
                    self.let_value(name, &mut v, line.span, scope);
                    self.hear(&v);
                }
                Err((span, m)) => self.diags.push(Diagnostic::error(span, m)),
            }
            return;
        }
        let mut c = Cursor::new(line);
        if let Some((kw, name, params, music)) = definition(&mut c) {
            self.hear(&c);
            if let Some(circle) = self.lib.motif_cycles.get(name) {
                let at = line.span.start + line.text.find(name).unwrap_or(0);
                self.diags.push(Diagnostic::error(
                    Span::new(at, at + name.len()),
                    Message::MotifCycle {
                        names: circle.clone(),
                    },
                ));
                return;
            }
            // A parameter's name follows the rules of a value's.
            for (i, (p, ps)) in params.iter().enumerate() {
                let bad = spelt_like_a_note(p)
                    || Dyn::parse(p).is_some()
                    || crate::words::is_any_keyword(p)
                    || self.lib.values.contains_key(*p)
                    || params[..i].iter().any(|(q, _)| q == p);
                if bad {
                    self.diags.push(Diagnostic::error(
                        *ps,
                        Message::BadParam {
                            name: p.to_string(),
                        },
                    ));
                    return;
                }
            }
            if spelt_like_a_note(name) {
                let at = line.span.start + line.text.find(name).unwrap_or(0);
                self.diags.push(Diagnostic::error(
                    Span::new(at, at + name.len()),
                    Message::DefinitionLikeANote {
                        name: name.to_string(),
                        what: if kw == "row" {
                            Defined::Row
                        } else {
                            Defined::Motif
                        },
                    },
                ));
                return;
            }
            if music.text.is_empty() {
                self.diags.push(Diagnostic::error(
                    line.span,
                    Message::EmptyDefinition {
                        name: name.to_string(),
                        row: kw == "row",
                    },
                ));
            } else if kw == "motif" {
                self.motif(music, &params);
            } else {
                self.row(music);
            }
            return;
        }
        let result = self.statement(&mut c, scope, part);
        self.hear(&c);
        match result {
            Ok((when, kind)) => {
                let cond = self.conds.iter().cloned().reduce(|a, b| a.and(b));
                if cond.is_some() {
                    if when != When::Bare {
                        self.diags
                            .push(Diagnostic::error(line.span, Message::CondWithTime));
                        return;
                    }
                    let fits = match &kind {
                        StmtKind::Play { .. }
                        | StmtKind::Add { .. }
                        | StmtKind::Mute { .. }
                        | StmtKind::Level { .. }
                        | StmtKind::Transform { .. }
                        | StmtKind::Solo(_)
                        | StmtKind::Breakdown
                        | StmtKind::Drop
                        | StmtKind::Print { .. } => true,
                        StmtKind::Param { sweep, value, .. } => {
                            sweep.is_none() && value.each.is_none()
                        }
                        _ => false,
                    };
                    if !fits {
                        self.diags
                            .push(Diagnostic::error(line.span, Message::CondKind));
                        return;
                    }
                }
                self.stmts.push(Stmt {
                    scope: scope.clone(),
                    part: part.cloned(),
                    when,
                    kind,
                    span: line.span,
                    cond,
                })
            }
            Err((span, msg)) => self.diags.push(Diagnostic::error(span, msg)),
        }
    }

    /// A pattern named in `play` or `add`, with its arguments when it takes
    /// them: `virada(0.8)` is the pattern `virada` read with `forca` = 0.8,
    /// made once for each set of arguments.
    fn called(&mut self, c: &mut Cursor, n: &str, s: Span) -> Result<Name, Fail> {
        let mut args = Vec::new();
        let mut end = s.end;
        if c.peek_here() == Some('(') {
            c.eat("(");
            if !c.eat(")") {
                loop {
                    let (v, vs) =
                        fixed_value(c, &self.lib)?.ok_or_else(|| expected(c, Thing::Value, "("))?;
                    args.push((v, vs));
                    if c.eat(",") {
                        continue;
                    }
                    if !c.eat(")") {
                        return Err(expected(c, Thing::Value, ","));
                    }
                    break;
                }
            }
            end = c.offset();
        }
        let span = Span::new(s.start, end);
        let want = self.templates.get(n).map_or(0, |(ps, _)| ps.len());
        if want != args.len() {
            return Err((
                span,
                Message::ArityMismatch {
                    name: n.to_string(),
                    want,
                    got: args.len(),
                },
            ));
        }
        if want == 0 {
            return Ok(name(n, s));
        }
        let shown: Vec<String> = args.iter().map(|(v, _)| crate::expr::show(*v)).collect();
        let instance = format!("{n}({})", shown.join(", "));
        if !self.instances.contains(&instance) {
            self.instances.push(instance.clone());
            let (params, block) = self.templates[n].clone();
            let scope = usize::MAX - 128 - self.instances.len();
            for (p, (v, vs)) in params.iter().zip(&args) {
                self.lib
                    .values
                    .insert(p.clone(), (crate::expr::as_expr(*v, *vs), Some(scope)));
            }
            self.lib.active.push(scope);
            self.nodes(&block.body, &Scope::Pattern(instance.clone()), None);
            self.lib.active.pop();
            for p in &params {
                if self
                    .lib
                    .values
                    .get(p)
                    .is_some_and(|(_, sc)| *sc == Some(scope))
                {
                    self.lib.values.remove(p);
                }
            }
        }
        Ok(name(&instance, span))
    }

    /// `seja raiz = lá2`: checks the name and the value where they are
    /// written. The value itself was collected before reading.
    fn let_value(&mut self, name: &str, c: &mut Cursor, line: Span, scope: &Scope) {
        {
            let text = c.text_of(line);
            let lead = text.len() - text.trim_start().len();
            let word = text.split_whitespace().next().unwrap_or("");
            let at = line.start + lead;
            crate::level::saw(Span::new(at, at + word.len()), crate::level::Feature::Let);
        }
        if self.in_loop > 0 {
            self.diags.push(Diagnostic::error(line, Message::LetInLoop));
            return;
        }
        let name_span = {
            let at = line.start + c.text_of(line).find(name).unwrap_or(0);
            Span::new(at, at + name.len())
        };
        let taken = if spelt_like_a_note(name) {
            Some(Message::ValueLikeANote {
                name: name.to_string(),
            })
        } else if Dyn::parse(name).is_some() || crate::words::is_any_keyword(name) {
            Some(Message::ValueLikeAKeyword {
                name: name.to_string(),
            })
        } else if let Some(by) = self.lib.taken.get(name) {
            Some(Message::ValueNameUsed {
                name: name.to_string(),
                by: *by,
            })
        } else if self.lib.motifs.contains_key(name) {
            Some(Message::ValueNameUsed {
                name: name.to_string(),
                by: crate::diag::Used::Motif,
            })
        } else if self.lib.rows.contains_key(name) {
            Some(Message::ValueNameUsed {
                name: name.to_string(),
                by: crate::diag::Used::Row,
            })
        } else if self.lib.lists.contains_key(name) {
            Some(Message::ValueNameUsed {
                name: name.to_string(),
                by: crate::diag::Used::List,
            })
        } else if self.defined.iter().any(|d| d == name) {
            Some(Message::ValueTwice {
                name: name.to_string(),
            })
        } else {
            None
        };
        if let Some(m) = taken {
            self.diags.push(Diagnostic::error(name_span, m));
            return;
        }
        self.defined.push(name.to_string());
        let e = match crate::expr::parse(c) {
            Ok(e) => e,
            Err((s, m)) => {
                self.diags.push(Diagnostic::error(s, m));
                return;
            }
        };
        if let Err(f) = self.end(c) {
            self.diags.push(Diagnostic::error(f.0, f.1));
            return;
        }
        let resolved = match self.lib.resolve(&e) {
            Ok(r) => r,
            Err((s, m)) => {
                self.diags.push(Diagnostic::error(s, m));
                return;
            }
        };
        // Its kinds are checked now, as if at the first bar of a round.
        let at_one = crate::expr::Ctx {
            bar: Some(1),
            round: Some(1),
            beat: Some(1),
            ..crate::expr::Ctx::fixed(self.lib.key_or_c())
        };
        if let Err(crate::expr::Why::Fail(s, m)) = crate::expr::eval(&resolved, &at_one) {
            self.diags.push(Diagnostic::error(s, m));
            return;
        }
        // A number written as it is gets a knob, at the top of the piece.
        if let (Some((n, span)), Scope::Top, true) =
            (e.literal(), scope, self.lib.active.is_empty())
        {
            if !matches!(e, crate::expr::Expr::Neg(..)) {
                self.knobs.push(crate::ast::ValueKnob {
                    name: name.to_string(),
                    span,
                    value: n.to_f64(),
                });
            }
        }
    }

    fn statement(
        &mut self,
        c: &mut Cursor,
        scope: &Scope,
        part: Option<&Name>,
    ) -> Result<(When, StmtKind), Fail> {
        // When.
        let start = c.offset();
        let at_save = c.clone();
        let literal_at = c.clone().word("at");
        if c.keyword("at") && {
            // `en el compás 9`, `no compasso 9`
            if c.word("el") {
                let e = c.offset();
                c.rename_last("at", None, Some(e));
            }
            literal_at || c.peek_keyword("bar")
        } {
            if !c.keyword("bar") {
                return Err(expected(c, Thing::BarNumber, "at"));
            }
            let (n, ns) =
                bar_number(c, &self.lib)?.ok_or_else(|| expected(c, Thing::BarNumber, "at bar"))?;
            if n == 0 {
                return Err((ns, Message::BarZero));
            }
            let mut said = format!("at bar {n}");
            let mut beat = None;
            // `at bar 9, beat 3` reads the same.
            {
                let s = c.clone();
                if !(c.eat(",") && c.peek_keyword("beat")) {
                    *c = s;
                }
            }
            if c.keyword("beat") {
                match c.number() {
                    Some((b, _)) if b >= 1.0 => {
                        said = format!("{said} beat {b}");
                        beat = Some(b);
                    }
                    _ => return Err(expected(c, Thing::Beat, &said)),
                }
            }
            if !c.eat(":") {
                return Err(expected(c, Thing::Colon, &said));
            }
            let kind = self.action(c, scope, part)?;
            let span = c.span_from(start);
            return Ok((
                match beat {
                    Some(beat) => When::AtBeat { bar: n, beat, span },
                    None => When::AtBar(n, span),
                },
                kind,
            ));
        }
        *c = at_save;
        // `from bar 9 to 16:`, `do compasso 9 ao 16:`, `desde el compás 9 hasta el 16:`
        {
            let save = c.clone();
            if c.keyword("from") && {
                c.rename_last("from@range", None, None);
                if c.word("el") {
                    let e = c.offset();
                    c.rename_last("from@range", None, Some(e));
                }
                c.keyword("bar") || c.keyword("bars")
            } {
                let (a, as_) = bar_number(c, &self.lib)?
                    .ok_or_else(|| expected(c, Thing::BarNumber, "from bar"))?;
                if a == 0 {
                    return Err((as_, Message::BarZero));
                }
                if !c.keyword("to") {
                    return Err(expected(c, Thing::RangeEnd, &format!("from bar {a}")));
                }
                c.rename_last("to@range", None, None);
                if c.word("el") || c.word("o") {
                    let e = c.offset();
                    c.rename_last("to@range", None, Some(e));
                }
                c.keyword("bar");
                let (z, zs) = bar_number(c, &self.lib)?
                    .ok_or_else(|| expected(c, Thing::RangeEnd, &format!("from bar {a}")))?;
                if z < a {
                    return Err((zs, Message::BadRange { from: a, to: z }));
                }
                if !c.eat(":") {
                    return Err(expected(c, Thing::Colon, &format!("from bar {a} to {z}")));
                }
                let kind = self.action(c, scope, part)?;
                return Ok((
                    When::Range {
                        from: a,
                        to: z,
                        span: c.span_from(start),
                    },
                    kind,
                ));
            }
            *c = save;
        }
        let every = c.keyword("every") || {
            let s = c.clone();
            let mut a = s.clone();
            a.skip_ws();
            let a_at = a.offset();
            let found = c.word("a") && c.keyword("every");
            if found {
                c.rename_last("every", Some(a_at), None);
            } else {
                *c = s;
            }
            found
        };
        if every {
            let (n, ns) =
                bar_number(c, &self.lib)?.ok_or_else(|| expected(c, Thing::Number, "every"))?;
            if n == 0 {
                return Err((ns, Message::BarZero));
            }
            let beats = c.keyword("beats") || c.keyword("beat");
            if beats {
                crate::level::saw(c.span_from(start), crate::level::Feature::EveryBeats);
            }
            if !beats && !(c.keyword("bars") || c.keyword("bar")) {
                return Err(expected(c, Thing::BarsWord, &format!("every {n}")));
            }
            let mut first = false;
            if !beats && c.eat(",") {
                if c.keyword("first") {
                    first = true;
                } else if !c.keyword("last") {
                    let r = c.rest();
                    return Err((
                        r.span,
                        Message::Unexpected {
                            text: r.text.to_string(),
                        },
                    ));
                }
            }
            if !c.eat(":") {
                return Err(expected(c, Thing::Colon, &format!("every {n} bars")));
            }
            let span = c.span_from(start);
            let kind = self.action(c, scope, part)?;
            return Ok((
                When::Every {
                    bars: n,
                    first,
                    span,
                    beats,
                },
                kind,
            ));
        }
        {
            let save = c.clone();
            if c.keyword("now") && c.eat(":") {
                let kind = self.action(c, scope, part)?;
                return Ok((When::Now, kind));
            }
            *c = save;
        }

        // The frame of the piece.
        if let Some(kind) = self.header(c)? {
            return Ok((When::Bare, kind));
        }
        Ok((When::Bare, self.action(c, scope, part)?))
    }

    /// `mostrar passo`, `mostrar compasso`, `mostrar seção`, `mostrar`:
    /// a value the console writes as the piece plays. A name that is not a
    /// value (a motif, a line) is told as such; a built-in that has no
    /// value here (`volta`, `tempo` outside a bar) is told as in a sum.
    fn print(&mut self, c: &mut Cursor, word: &str) -> Result<StmtKind, Fail> {
        use crate::expr::{Builtin, Ctx, Expr, Why};
        let lang = match crate::words::fold(word).as_str() {
            "show" => crate::diag::Lang::En,
            "muestra" | "muestre" => crate::diag::Lang::Es,
            _ => crate::diag::Lang::Pt,
        };
        if c.at_end() {
            return Ok(StmtKind::Print {
                what: crate::ast::Printed::All,
                lang,
            });
        }
        c.skip_ws();
        let from = c.offset();
        let e = crate::expr::parse(c)?;
        // What is written, parentheses and all: `200 Hz * (compasso mod 4 + 1)`.
        let written = Span::new(from, c.offset().max(from));
        self.end(c)?;
        if let Expr::Builtin(Builtin::Section, _) = e {
            return Ok(StmtKind::Print {
                what: crate::ast::Printed::Section,
                lang,
            });
        }
        if let Expr::Name(n, s) = &e {
            if !self.lib.sees(n) {
                let by = self.lib.taken.get(n.as_str()).copied().or_else(|| {
                    use crate::diag::Used;
                    if self.lib.motifs.contains_key(n.as_str()) {
                        Some(Used::Motif)
                    } else if self.lib.rows.contains_key(n.as_str()) {
                        Some(Used::Row)
                    } else if self.lib.lists.contains_key(n.as_str()) {
                        Some(Used::List)
                    } else {
                        None
                    }
                });
                if let Some(by) = by {
                    return Err((
                        *s,
                        Message::ShowNotValue {
                            name: n.clone(),
                            by,
                        },
                    ));
                }
            }
        }
        let r = self.lib.resolve(&e)?;
        let at_one = Ctx {
            bar: Some(1),
            ..Ctx::fixed(self.lib.key_or_c())
        };
        match crate::expr::eval(&r, &at_one) {
            Ok(_) => {}
            Err(Why::Fail(s, m)) => return Err((s, m)),
            Err(Why::Needs(b, s)) => {
                let m = match b {
                    Builtin::Loop => Message::LoopWithoutRound,
                    Builtin::Beat => Message::BeatOutsideBar,
                    _ => Message::SectionNotYet,
                };
                return Err((s, m));
            }
        }
        let label = c
            .text_of(written)
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        Ok(StmtKind::Print {
            what: crate::ast::Printed::Value { expr: r, label },
            lang,
        })
    }

    /// `meter: 4/4`, `tempo: 96`, `key: A minor`, `tuning: just`, `pickup: beat 4`,
    /// `seed 7`, `form: intro verse x2`.
    fn header(&mut self, c: &mut Cursor) -> Result<Option<StmtKind>, Fail> {
        let save = c.clone();
        let Some((word, ws)) = c.name() else {
            return Ok(None);
        };
        let word = crate::words::which(
            word,
            &["seed", "meter", "tempo", "key", "tuning", "pickup", "form"],
        )
        .map_or_else(|| word.to_lowercase(), String::from);
        if ["seed", "meter", "tempo", "key", "tuning", "pickup", "form"].contains(&word.as_str()) {
            c.heard(ws, &word);
        }
        if word == "seed" {
            c.eat(":");
            if c.keyword("random") {
                return Ok(Some(StmtKind::Seed(Seed::Random)));
            }
            let (n, _) = c
                .integer()
                .ok_or_else(|| expected(c, Thing::Number, "seed"))?;
            self.end(c)?;
            return Ok(Some(StmtKind::Seed(Seed::Fixed(n as u64))));
        }
        if !c.eat(":") {
            *c = save;
            return Ok(None);
        }
        let kind = match word.as_str() {
            "meter" => StmtKind::Meter(meter(c)?),
            "tempo" => StmtKind::Tempo(tempo(c, "tempo:", &self.lib)?),
            "key" => StmtKind::Key(key(c)?),
            "tuning" => StmtKind::Tuning(tuning(c)?),
            "pickup" => {
                if !c.keyword("beat") {
                    return Err(expected(c, Thing::Beat, "pickup:"));
                }
                let (n, ns) = c
                    .integer()
                    .ok_or_else(|| expected(c, Thing::Beat, "pickup:"))?;
                if n == 0 {
                    return Err((ns, Message::BadPickup { beat: 0, beats: 4 }));
                }
                StmtKind::Pickup(n)
            }
            "form" => {
                let mut entries = Vec::new();
                let mut ends = false;
                loop {
                    // `form: intro verse chorus once`: played through, the
                    // piece ends.
                    if !entries.is_empty() && once(c) {
                        ends = true;
                        break;
                    }
                    let Some((n, s)) = c.name() else {
                        break;
                    };
                    let mut times = 1;
                    if let Some(t) = times_suffix(c) {
                        times = t;
                    }
                    entries.push(FormEntry {
                        section: name(n, s),
                        times,
                    });
                }
                if entries.is_empty() {
                    return Err(expected(c, Thing::Name, "form:"));
                }
                StmtKind::Form(entries, ends)
            }
            _ => {
                *c = save;
                return Ok(None);
            }
        };
        self.end(c)?;
        Ok(Some(kind))
    }

    fn end(&mut self, c: &mut Cursor) -> Result<(), Fail> {
        if c.at_end() {
            Ok(())
        } else {
            let r = c.rest();
            Err((
                r.span,
                Message::Unexpected {
                    text: r.text.to_string(),
                },
            ))
        }
    }

    /// Everything that can also follow `at bar N:`.
    fn action(
        &mut self,
        c: &mut Cursor,
        scope: &Scope,
        part: Option<&Name>,
    ) -> Result<StmtKind, Fail> {
        // `no compasso 9: seja x = 3`: a value does not change with time.
        if let Some((_, Ok(_) | Err(_))) = let_parts(&mut c.clone()) {
            return Err((c.clone().rest().span, Message::LetWithTime));
        }
        let save = c.clone();
        let Some((words, pspan)) = c.path() else {
            let r = c.rest();
            return Err((r.span, Message::UnknownLine));
        };
        let first = crate::words::which(
            words[0],
            &[
                "play", "add", "tempo", "meter", "key", "swing", "rubato", "humanize", "show",
            ],
        )
        .map_or_else(|| words[0].to_lowercase(), String::from);

        // `name = music` or `path = value`.
        if c.eat("=") {
            return self.assignment(c, &words, pspan, scope, part);
        }
        if words.len() == 1
            && ["play", "add", "tempo", "meter", "key", "show"].contains(&first.as_str())
        {
            c.heard(pspan, &first);
        }

        if words.len() == 1 {
            match first.as_str() {
                "play" => {
                    let mut entries = Vec::new();
                    loop {
                        let (n, s) = c.name().ok_or_else(|| expected(c, Thing::Name, "play"))?;
                        if self.lib.sees(n) {
                            return Err((
                                s,
                                Message::PlayValue {
                                    name: n.to_string(),
                                },
                            ));
                        }
                        let pattern = self.called(c, n, s)?;
                        let times = times_suffix(c).unwrap_or(1);
                        entries.push(PlayEntry { pattern, times });
                        if !c.eat(",") {
                            break;
                        }
                    }
                    let once = once(c);
                    self.end(c)?;
                    return Ok(StmtKind::Play { entries, once });
                }
                "show" => {
                    crate::level::saw(pspan, crate::level::Feature::Show);
                    return self.print(c, words[0]);
                }
                "add" => {
                    let (n, s) = c.name().ok_or_else(|| expected(c, Thing::Name, "add"))?;
                    let pattern = self.called(c, n, s)?;
                    let once = once(c);
                    self.end(c)?;
                    return Ok(StmtKind::Add { pattern, once });
                }
                "tempo" => {
                    if c.keyword("primo") {
                        // `tempo primo` is Italian, as the score writes it.
                        c.said.retain(|(s, _)| *s != pspan);
                        c.said.pop();
                        self.end(c)?;
                        return Ok(StmtKind::TempoChange(TempoChange::Primo));
                    }
                    let from = tempo(c, "tempo", &self.lib)?;
                    if c.eat("->") {
                        let to = tempo(c, "->", &self.lib)?;
                        let length = over_length(c, &self.lib)?;
                        self.end(c)?;
                        return Ok(StmtKind::TempoChange(TempoChange::Ramp {
                            from: Some(from),
                            to,
                            length,
                        }));
                    }
                    self.end(c)?;
                    return Ok(StmtKind::TempoChange(TempoChange::Set(from)));
                }
                "rit" | "rall" | "accel" | "ritardando" | "rallentando" | "accelerando" => {
                    if !c.keyword("to") {
                        return Err(expected(c, Thing::Number, &first));
                    }
                    let to = tempo(c, "to", &self.lib)?;
                    let length = over_length(c, &self.lib)?;
                    self.end(c)?;
                    return Ok(StmtKind::TempoChange(TempoChange::Ramp {
                        from: None,
                        to,
                        length,
                    }));
                }
                "a" if c.keyword("tempo") => {
                    // `a tempo` is Italian, as the score writes it.
                    c.said.pop();
                    self.end(c)?;
                    return Ok(StmtKind::TempoChange(TempoChange::ATempo));
                }
                "meter" => {
                    let m = meter(c)?;
                    self.end(c)?;
                    return Ok(StmtKind::MeterChange(m));
                }
                "key" => {
                    let k = key(c)?;
                    self.end(c)?;
                    return Ok(StmtKind::KeyChange(k));
                }
                "swing" | "rubato" | "humanize" => {
                    *c = save;
                    let feel = feel(c)?;
                    self.end(c)?;
                    return Ok(StmtKind::Feel { target: None, feel });
                }
                _ => {}
            }
        }

        // Gestures for the stage: `breakdown`, `drop`, `build over 8 bars`,
        // `solo bass`, `groove house`. Not when a part of that name is
        // addressed (`drop: out`).
        let addressed = c.clone().eat(":");
        let gesture =
            crate::words::which(words[0], &["breakdown", "drop", "build", "solo", "groove"]);
        if let (1, false, Some(g)) = (words.len(), addressed, gesture) {
            if g != "solo" {
                c.heard(pspan, g);
            }
            match g {
                "breakdown" => {
                    self.end(c)?;
                    return Ok(StmtKind::Breakdown);
                }
                "drop" => {
                    self.end(c)?;
                    return Ok(StmtKind::Drop);
                }
                "build" => {
                    let length = if c.at_end() {
                        Length {
                            count: 4.0,
                            unit: TimeUnit::Bars,
                        }
                    } else {
                        over_length(c, &self.lib)?
                    };
                    self.end(c)?;
                    return Ok(StmtKind::Build(length));
                }
                "solo" => {
                    let (n, s) = c.name().ok_or_else(|| expected(c, Thing::Name, "solo"))?;
                    let off = crate::words::which(n, &["off", "all"]).is_some();
                    self.end(c)?;
                    return Ok(StmtKind::Solo((!off).then(|| name(n, s))));
                }
                _ => {
                    let (n, s) = c.name().ok_or_else(|| expected(c, Thing::Name, "groove"))?;
                    self.end(c)?;
                    return Ok(StmtKind::Groove(name(n, s)));
                }
            }
        }

        // `bass: ...` commands addressed to a part.
        if words.len() == 1 && c.eat(":") {
            let target = name(words[0], pspan);
            return self.part_command(c, target);
        }

        // `bass.wave`, `arp.roll`: a drawing under the line.
        if words.len() >= 2 {
            let last = words.last().unwrap();
            let visual = if crate::words::is(last, "wave") {
                Some(Visual::Wave)
            } else if crate::words::is(last, "roll") {
                Some(Visual::Roll)
            } else {
                None
            };
            if let Some(visual) = visual {
                c.heard(
                    Span::new(pspan.end - last.len(), pspan.end),
                    if visual == Visual::Wave {
                        "wave"
                    } else {
                        "roll"
                    },
                );
                let target = words[..words.len() - 1].join(".");
                let tspan = Span::new(pspan.start, pspan.start + target.len());
                self.end(c)?;
                return Ok(StmtKind::Show {
                    target: name(&target, tspan),
                    visual,
                });
            }
        }

        // `hh.rotate 1`
        if words.len() >= 2 {
            let verb = words.last().unwrap().to_lowercase();
            let vspan = Span::new(pspan.end - words.last().unwrap().len(), pspan.end);
            let named = crate::words::which(
                &verb,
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
                ],
            );
            if let Some(t) = self.transform(c, &verb)? {
                if let Some(v) = named {
                    c.heard(vspan, v);
                }
                let tspan = Span::new(
                    pspan.start,
                    pspan.start + words[..words.len() - 1].join(".").len(),
                );
                self.end(c)?;
                return Ok(StmtKind::Transform {
                    target: name(&words[..words.len() - 1].join("."), tspan),
                    transform: t,
                });
            }
        }

        // A signal chain inside a part block: `synth.saw -> lowpass`.
        *c = save;
        if c.clone().rest().text.contains("->") {
            let units = chain(c)?;
            return Ok(StmtKind::Chain {
                target: part.cloned(),
                units,
            });
        }

        let r = c.rest();
        if let Some(s) = crate::suggest::closest(words[0], crate::suggest::KEYWORDS.iter().copied())
        {
            return Err((
                pspan,
                Message::UnknownWord {
                    word: words[0].to_string(),
                    suggestion: s.to_string(),
                },
            ));
        }
        Err((r.span, Message::UnknownLine))
    }

    fn assignment(
        &mut self,
        c: &mut Cursor,
        words: &[&str],
        pspan: Span,
        scope: &Scope,
        part: Option<&Name>,
    ) -> Result<StmtKind, Fail> {
        if c.at_end() {
            return Err((
                Span::new(pspan.start, c.offset()),
                nothing_after_equals(words, part),
            ));
        }
        let is_number = matches!(c.peek(), Some(ch) if ch.is_ascii_digit() || ch == '+' || ch == '-' && c.clone().number().is_some());
        // `hh = 2[c c c] c c` is music: a group across two beats.
        let tuplet = {
            let mut t = c.clone();
            t.number().is_some() && t.peek() == Some('[')
        };
        // `volume = forca`, `melodia = raiz`: a value after `=`.
        let known = crate::params::lookup(words[0]).is_some();
        let first_value = c.clone().name().is_some_and(|(w, _)| self.lib.sees(w));
        let starts_value = first_value || {
            let mut t = c.clone();
            known
                && (t.peek() == Some('(')
                    || t.name()
                        .is_some_and(|(w, _)| crate::words::builtin(w).is_some()))
        };
        if words.len() == 1 && first_value && !known {
            let r = c.rest();
            return Err((
                r.span,
                Message::LineFromValue {
                    line: words[0].to_string(),
                    value: r.text.to_string(),
                },
            ));
        }
        if words.len() > 1 || (is_number && !tuplet) || starts_value {
            let value = param_number(c, &self.lib, false)?
                .ok_or_else(|| expected(c, Thing::Value, &words.join(".")))?;
            let sweep = sweep(c, &self.lib)?;
            self.end(c)?;
            let mut off = pspan.start;
            let path = words
                .iter()
                .map(|w| {
                    let n = name(w, Span::new(off, off + w.len()));
                    off += w.len() + 1;
                    n
                })
                .collect();
            return Ok(StmtKind::Param { path, value, sweep });
        }
        let line_name = words[0];
        // `levada = d u`: `levada` is the ready-made groove; a line of
        // strums is `batida`.
        if crate::words::fold(line_name) == "levada" {
            return Err((pspan, Message::LevadaLine));
        }
        let kind = line_kind(line_name, part.map(|p| p.text.as_str()));
        // `arp = up 16ths`: an arpeggiator; `arp = | c4 e g c5 |` is a
        // melody like any other.
        if crate::words::is(line_name, "arp") {
            let whole = c.clone().rest();
            if let Some(style) = arp_style(c)? {
                self.end(c)?;
                return Ok(StmtKind::Line(LineDef {
                    name: name(line_name, pspan),
                    kind: LineKind::Arp,
                    bars: vec![arp_bar(style, whole.span)],
                    music_span: whole.span,
                    variants: Vec::new(),
                }));
            }
        }
        let music = c.rest();
        let mut variants = Vec::new();
        let bars = if let Some((bars, lengths)) = self.list_melody(music.text, music.span, kind) {
            variants = lengths;
            bars
        } else {
            crate::music::music_of(
                &self.lib,
                &mut self.diags,
                music.text,
                music.span.start,
                kind,
            )
        };
        let _ = scope;
        Ok(StmtKind::Line(LineDef {
            name: name(line_name, pspan),
            kind,
            bars,
            music_span: music.span,
            variants,
        }))
    }

    /// Checks a motif where it is written: beats with no bar lines, read as
    /// notes or, failing that, as drums.
    fn motif(&mut self, music: Line, params: &[(&str, Span)]) {
        if let (Some((_, a)), Some((_, z))) = (params.first(), params.last()) {
            crate::level::saw(a.join(*z), crate::level::Feature::Parameters);
        }
        // A motif with parameters is checked with each standing for the
        // first degree; what its arguments make wrong is told where it is
        // called.
        let saved = self.lib.clone();
        let scope = usize::MAX - 64;
        for (p, ps) in params {
            self.lib.values.insert(
                p.to_string(),
                (crate::expr::Expr::Num(Ratio::ONE, *ps), Some(scope)),
            );
        }
        self.lib.active.push(scope);
        self.motif_body(music);
        self.lib = saved;
    }

    fn motif_body(&mut self, music: Line) {
        if let Some(i) = music.text.find('|') {
            let at = music.span.start + i;
            self.diags.push(Diagnostic::error(
                Span::new(at, at + 1),
                Message::MotifWithBars,
            ));
            return;
        }
        let mut notes = Vec::new();
        parse_music_with(
            music.text,
            music.span.start,
            LineKind::Pitched,
            &mut notes,
            &self.lib,
            false,
        );
        if notes
            .iter()
            .any(|d| d.severity == crate::diag::Severity::Error)
        {
            let mut drums = Vec::new();
            parse_music_with(
                music.text,
                music.span.start,
                LineKind::Drums,
                &mut drums,
                &self.lib,
                false,
            );
            if !drums
                .iter()
                .any(|d| d.severity == crate::diag::Severity::Error)
            {
                self.diags.extend(drums);
                return;
            }
        }
        self.diags.extend(notes);
    }

    /// Checks a row: every token a note, and a twelve-note row with each
    /// pitch class once.
    fn row(&mut self, music: Line) {
        let (_, bad, repeated) = motifs::read_row(music.text);
        let base = music.span.start;
        for (at, len) in bad {
            self.diags.push(Diagnostic::error(
                Span::new(base + at, base + at + len),
                Message::BadRowNote {
                    text: music.text[at..at + len].to_string(),
                },
            ));
        }
        if let Some((at, len)) = repeated {
            self.diags.push(Diagnostic::warning(
                Span::new(base + at, base + at + len),
                Message::RowRepeats {
                    note: music.text[at..at + len].to_string(),
                },
            ));
        }
    }

    /// `temas.2` or `temas.all` from a list: the melody's bars.
    fn list_melody(
        &mut self,
        text: &str,
        span: Span,
        kind: LineKind,
    ) -> Option<(Vec<Bar>, Vec<usize>)> {
        // `| temas.random |` alone between bar lines is the whole line drawn.
        let inner = text.trim().trim_matches('|').trim();
        let alone = !inner.contains(char::is_whitespace)
            && inner
                .split_once('.')
                .is_some_and(|(_, w)| crate::words::is(w, "random"));
        let text = if alone { inner } else { text };
        let (name, which) = text.trim().split_once('.')?;
        let items = self.lib.lists.get(name)?.clone();
        let random = crate::words::is(which, "random");
        let chosen: Vec<&Source> = if crate::words::is(which, "all") || random {
            items.iter().collect()
        } else {
            let index: usize = which.parse().ok()?;
            match index.checked_sub(1).and_then(|i| items.get(i)) {
                Some(item) => vec![item],
                None => {
                    self.diags.push(Diagnostic::error(
                        span,
                        Message::ListIndex {
                            name: name.to_string(),
                            index,
                            count: items.len(),
                        },
                    ));
                    return Some((Vec::new(), Vec::new()));
                }
            }
        };
        // The melodies' own mistakes are told in the list.
        let mut quiet = Vec::new();
        let mut bars = Vec::new();
        let mut lengths = Vec::new();
        for item in chosen {
            let these = crate::music::music_of(&self.lib, &mut quiet, &item.text, item.base, kind);
            lengths.push(these.len());
            bars.extend(these);
        }
        Some((bars, if random { lengths } else { Vec::new() }))
    }

    fn part_command(&mut self, c: &mut Cursor, target: Name) -> Result<StmtKind, Fail> {
        // `todos: fora` is `all: out`.
        let target = if crate::words::is(&target.text, "all") {
            name("all", target.span)
        } else {
            target
        };
        let save = c.clone();
        let arrow = c.clone().rest().text.contains("->");
        // `andamento: 120`: a header said in Portuguese or Spanish.
        if let Some(h) = crate::suggest::header_for(&target.text).filter(|_| !arrow) {
            return Err((
                target.span,
                Message::UnknownHeader {
                    word: target.text.clone(),
                    suggestion: h.to_string(),
                },
            ));
        }
        if let Some((w, _)) = c.name() {
            let w = w.to_lowercase();
            if let Some(d) = Dyn::parse(&w) {
                if c.at_end() {
                    return Ok(StmtKind::Level { target, dynamic: d });
                }
            }
            let w = crate::words::which(&w, &["out", "in", "duck"]).map_or(w, String::from);
            if (w == "out" || w == "in") && c.at_end() {
                return Ok(StmtKind::Mute {
                    target,
                    muted: w == "out",
                });
            }
            if w == "duck" {
                return self.duck(c, target);
            }
            match w.as_str() {
                "cresc" | "crescendo" | "dim" | "decresc" | "diminuendo" => {
                    if !c.keyword("to") {
                        return Err(expected(c, Thing::Dynamic, &w));
                    }
                    let (dw, ds) = c.name().ok_or_else(|| expected(c, Thing::Dynamic, "to"))?;
                    let d = Dyn::parse(dw).ok_or((
                        ds,
                        Message::Expected {
                            what: Thing::Dynamic,
                            after: "to".into(),
                        },
                    ))?;
                    let length = over_length(c, &self.lib)?;
                    self.end(c)?;
                    return Ok(StmtKind::LevelRamp {
                        target,
                        to: LevelTarget::Dynamic(d),
                        length,
                    });
                }
                "fade" => {
                    let to = if c.keyword("out") {
                        LevelTarget::Silence
                    } else if c.keyword("in") {
                        LevelTarget::Dynamic(Dyn::Mf)
                    } else {
                        return Err(expected(c, Thing::Bars, "fade"));
                    };
                    let length = over_length(c, &self.lib)?;
                    self.end(c)?;
                    return Ok(StmtKind::LevelRamp { target, to, length });
                }
                w if crate::words::which(w, &["swing", "rubato", "humanize"]).is_some() => {
                    *c = save;
                    let feel = feel(c)?;
                    self.end(c)?;
                    return Ok(StmtKind::Feel {
                        target: Some(target),
                        feel,
                    });
                }
                _ => {}
            }
        }
        *c = save.clone();
        match chain(c) {
            Ok(units) => Ok(StmtKind::Chain {
                target: Some(target),
                units,
            }),
            // A chain gone wrong is told as it is; anything else is not a
            // command for a part, or a misspelt header.
            Err(e) if arrow => Err(e),
            Err(_) => Err(
                match crate::suggest::closest(&target.text, crate::suggest::HEADERS.iter().copied())
                {
                    Some(h) => (
                        target.span,
                        Message::UnknownHeader {
                            word: target.text.clone(),
                            suggestion: h.to_string(),
                        },
                    ),
                    None => (
                        save.clone().rest().span,
                        Message::BadPartCommand {
                            part: target.text.clone(),
                        },
                    ),
                },
            ),
        }
    }

    /// `pad: duck by kick 70% over 1 beat`: how much and for how long, 70%
    /// and a beat when not said. `abaixa com o bumbo`, `agacha con el bombo`.
    fn duck(&mut self, c: &mut Cursor, target: Name) -> Result<StmtKind, Fail> {
        if !c.keyword("by") {
            return Err(expected(c, Thing::DuckSource, "duck"));
        }
        // `com o bumbo`, `con el bombo`, `by the kick`.
        {
            let s = c.clone();
            let article = ["the", "o", "a", "os", "as", "el", "la", "los", "las"]
                .iter()
                .any(|a| c.word(a));
            if !article || c.clone().name().is_none() {
                *c = s;
            }
        }
        let (words, sspan) = c
            .path()
            .ok_or_else(|| expected(c, Thing::DuckSource, "duck by"))?;
        let source = name(&words.join("."), sspan);
        // As a mix's number is written: `70%`, or `0.7`.
        let mut amount = 0.7;
        if let Some((n, ns)) = c.number() {
            amount = if c.eat("%") { n / 100.0 } else { n };
            if !(0.0..=1.0).contains(&amount) {
                return Err((c.span_from(ns.start), Message::DuckAmount { amount }));
            }
        }
        let back = if c.keyword("over") {
            length(c, "over", &self.lib)?
        } else {
            Length {
                count: 1.0,
                unit: TimeUnit::Beats,
            }
        };
        self.end(c)?;
        Ok(StmtKind::Duck {
            target,
            source,
            amount,
            length: back,
        })
    }

    fn transform(&mut self, c: &mut Cursor, verb: &str) -> Result<Option<Transform>, Fail> {
        let verb = crate::words::which(
            verb,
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
            ],
        )
        .unwrap_or(verb);
        use crate::expr::Val;
        let known = ["rotate", "density", "velocity", "transpose", "fast", "slow"];
        // The number a verb takes: as written, or computed from values.
        let (val, vs) = if known.contains(&verb) {
            fixed_value(c, &self.lib)?.ok_or_else(|| expected(c, Thing::Number, verb))?
        } else {
            (Val::Num(Ratio::ZERO), Span::default())
        };
        let wrong = |want| {
            Err((
                vs,
                Message::WrongKind {
                    want,
                    got: Some(val),
                },
            ))
        };
        // `rotate 1.5`, `transpose -1.5`: whole numbers only, told rather
        // than cut.
        let whole = |n: Ratio| -> Result<i64, Fail> {
            if n.is_integer() {
                Ok(n.num())
            } else {
                Err((
                    vs,
                    Message::NotWhole {
                        verb: verb.to_string(),
                        value: n.to_f64(),
                    },
                ))
            }
        };
        Ok(Some(match verb {
            "rotate" => match val {
                Val::Num(n) => Transform::Rotate(whole(n)?),
                _ => return wrong(crate::diag::Wanted::WholeNumber),
            },
            "density" => match val {
                // `density 0.5` would keep half a percent of the hits: a
                // number without `%` counts percent, so a fraction of one
                // is surely meant as a share.
                Val::Num(n) if n > Ratio::ZERO && n < Ratio::ONE => {
                    return Err((vs, Message::DensityFraction { value: n.to_f64() }));
                }
                Val::Num(n) | Val::Percent(n) => Transform::Density(n.to_f64()),
                _ => return wrong(crate::diag::Wanted::Number),
            },
            "velocity" => match val {
                Val::Num(n) => Transform::Velocity(n.to_f64()),
                Val::Percent(n) => Transform::Velocity(n.to_f64() / 100.0),
                _ => return wrong(crate::diag::Wanted::Number),
            },
            // Semitones when no unit is written, as before, with a word:
            // `+n` alone counts degrees everywhere else.
            "transpose" => match val {
                Val::Num(n) => {
                    let n = whole(n)?;
                    self.diags
                        .push(Diagnostic::warning(vs, Message::TransposeUnit { steps: n }));
                    Transform::Transpose(n)
                }
                Val::Semitones(n) => Transform::Transpose(whole(n)?),
                Val::Degrees(n) => Transform::Degrees(whole(n)?),
                _ => return wrong(crate::diag::Wanted::WholeNumber),
            },
            // The same names as motifs and rows take.
            v if crate::motifs::mirror(v).is_some() => match crate::motifs::mirror(v) {
                Some((true, true)) => Transform::RetroInvert,
                Some((true, false)) => Transform::Invert,
                _ => Transform::Retrograde,
            },
            "augment" => Transform::Augment,
            "diminish" => Transform::Diminish,
            // `hh.fast 2`, `bass.slow 3`: whole numbers, so every bar lands
            // on a bar line.
            "fast" | "slow" => match val {
                Val::Num(n) if n.is_integer() && (1..=16).contains(&n.num()) => {
                    if verb == "fast" {
                        Transform::Fast(n.num() as u32)
                    } else {
                        Transform::Slow(n.num() as u32)
                    }
                }
                Val::Num(n) => {
                    return Err((
                        vs,
                        Message::BadSpeed {
                            verb: verb.to_string(),
                            times: n.to_f64(),
                        },
                    ));
                }
                _ => return wrong(crate::diag::Wanted::WholeNumber),
            },
            // `lead.echo 1 eighth`, `lead.echo 3 sixteenths x2`.
            "echo" => {
                let length = length(c, "echo", &self.lib)?;
                let times = times_suffix(c).unwrap_or(1).min(8);
                Transform::Echo { length, times }
            }
            _ => return Ok(None),
        }))
    }
}

/// What is missing after a bare `=`: a number for a parameter (`volume`,
/// `reverb.mix`, `bass.volume`), the music for a line.
fn nothing_after_equals(words: &[&str], part: Option<&Name>) -> Message {
    let written = words.join(".");
    let param = match crate::params::lookup(&written) {
        Some(info) => Some((info, false)),
        // `bass.reverb.mix`: a part's parameter.
        None if words.len() > 1 => crate::params::lookup(&words[1..].join(".")).map(|i| (i, true)),
        None => None,
    };
    match param {
        Some((info, part_named)) => Message::MissingNumber {
            example: Some(if info.unit.is_empty() {
                info.default.to_string()
            } else {
                format!("{} {}", info.default, info.unit)
            }),
            every_part: !part_named && part.is_none(),
            name: written,
        },
        // A path is always a parameter, if one not known.
        None if words.len() > 1 => Message::MissingNumber {
            name: written,
            example: None,
            every_part: false,
        },
        None => Message::EmptyLine { name: written },
    }
}

/// How the line's symbols are read, from its name and the part it is in.
pub fn line_kind(line: &str, part: Option<&str>) -> LineKind {
    let l = line.to_lowercase();
    if crate::words::is(&l, "chords") {
        return LineKind::Chords;
    }
    if crate::words::is(&l, "strum") {
        return LineKind::Strum;
    }
    if let Some(p) = Perc::named(line) {
        return LineKind::Percussion(p);
    }
    let in_drums = part.is_some_and(|p| DRUM_PARTS.contains(&p.to_lowercase().as_str()));
    if in_drums || DRUM_LINES.contains(&l.as_str()) {
        return LineKind::Drums;
    }
    LineKind::Pitched
}

/// `up 16ths`, `sobe e desce 8ths 2 oitavas`, `random triplets`: an
/// arpeggiator's way, its steps (sixteenths when not said) and over how many
/// octaves it goes. Nothing when the music does not start with a way, so a
/// line called `arp` may still be a melody.
fn arp_style(c: &mut Cursor) -> Result<Option<ArpStyle>, Fail> {
    let save = c.clone();
    let Some((w, _)) = c.name() else {
        return Ok(None);
    };
    let mut way = match crate::words::which(w, &["up", "down", "updown", "random"]) {
        Some("up") => ArpWay::Up,
        Some("down") => ArpWay::Down,
        Some("updown") => ArpWay::UpDown,
        Some(_) => ArpWay::Random,
        None => {
            *c = save;
            return Ok(None);
        }
    };
    let mut said = w.to_string();
    // `up and down`, `sobe e desce`, `sube y baja`, `up down`.
    if way == ArpWay::Up {
        let s = c.clone();
        c.keyword("and");
        match c.name() {
            Some((d, _)) if crate::words::is(d, "down") => {
                way = ArpWay::UpDown;
                said = format!("{w} {d}");
            }
            _ => *c = s,
        }
    }
    let mut step = ArpStep::Note(16);
    let mut octaves = 1;
    while !c.at_end() {
        let here = c.clone();
        if let Some((n, ns)) = c.integer() {
            match c.name() {
                // `16ths`, `8ths`, `32nds`
                Some((u, _)) if ["ths", "th", "nds", "nd"].contains(&u) => {
                    if ![8, 16, 32].contains(&n) {
                        *c = here;
                        return Err(expected(c, Thing::ArpStep, &said));
                    }
                    step = ArpStep::Note(n as u32);
                }
                Some((u, _)) if crate::words::is(u, "octaves") || crate::words::is(u, "octave") => {
                    if !(1..=4).contains(&n) {
                        return Err((ns, Message::ArpOctaves { count: n }));
                    }
                    octaves = n as u8;
                }
                _ => {
                    *c = here;
                    return Err(expected(c, Thing::ArpStep, &said));
                }
            }
            continue;
        }
        let word = c.name().map(|(u, _)| {
            crate::words::which(
                u,
                &[
                    "eighth",
                    "eighths",
                    "sixteenth",
                    "sixteenths",
                    "triplets",
                    "beat",
                    "beats",
                ],
            )
        });
        step = match word {
            Some(Some("eighth" | "eighths")) => ArpStep::Note(8),
            Some(Some("sixteenth" | "sixteenths")) => ArpStep::Note(16),
            Some(Some("triplets")) => ArpStep::PerBeat(3),
            Some(Some(_)) => ArpStep::PerBeat(1),
            _ => {
                *c = here;
                return Err(expected(c, Thing::ArpStep, &said));
            }
        };
    }
    Ok(Some(ArpStyle { way, step, octaves }))
}

/// The bar an arpeggiator is written as: one step, which the meter of each
/// bar it plays in turns into as many as fit (see `model`).
fn arp_bar(style: ArpStyle, span: Span) -> Bar {
    Bar {
        span,
        content: BarContent::Beats(vec![Beat {
            slots: vec![Slot::Hit(Hit::new(Sound::Arp(style), span))],
            span,
            len: 1,
            fill: false,
        }]),
        repeat_start: false,
        ending: None,
        repeat_end: None,
        markers: Vec::new(),
        jump: None,
    }
}

fn meter(c: &mut Cursor) -> Result<Meter, Fail> {
    let r = c.clone().rest();
    let text: String = r.text.split_whitespace().next().unwrap_or("").to_string();
    if text.is_empty() {
        return Err(expected(c, Thing::Meter, "meter"));
    }
    let m = Meter::parse(&text).ok_or((
        Span::new(r.span.start, r.span.start + text.len()),
        Message::BadMeter { text: text.clone() },
    ))?;
    // Consume the meter's characters.
    let skip = text.len();
    let rest = c.rest();
    let said = std::mem::take(&mut c.said);
    *c = Cursor::from_str(&rest.text[skip..], rest.span.start + skip);
    c.said = said;
    // `7/8 = 2+2+3`: how the units group into beats.
    if c.eat("=") {
        let r = c.clone().rest();
        let groups = r.text.split_whitespace().next().unwrap_or("");
        let grouped = m.grouped(groups).ok_or((
            Span::new(r.span.start, r.span.start + groups.len()),
            Message::BadMeterGroups {
                text: groups.to_string(),
                units: m.num,
            },
        ))?;
        let rest = c.rest();
        let said = std::mem::take(&mut c.said);
        *c = Cursor::from_str(&rest.text[groups.len()..], rest.span.start + groups.len());
        c.said = said;
        return Ok(grouped);
    }
    Ok(m)
}

fn tempo(c: &mut Cursor, after: &str, lib: &Library) -> Result<f64, Fail> {
    let save = c.clone();
    let Some((v, s)) = fixed_value(c, lib)? else {
        *c = save;
        return Err(expected(c, Thing::Number, after));
    };
    let v = match v {
        crate::expr::Val::Num(n) => n.to_f64(),
        got => {
            return Err((
                s,
                Message::WrongKind {
                    want: crate::diag::Wanted::Number,
                    got: Some(got),
                },
            ));
        }
    };
    c.keyword("bpm");
    if !(10.0..=400.0).contains(&v) {
        return Err((s, Message::TempoOutOfRange { bpm: v }));
    }
    Ok(v)
}

/// An expression that must not change as the piece plays, computed now:
/// `None` when there is no expression here at all.
fn fixed_value(c: &mut Cursor, lib: &Library) -> Result<Option<(crate::expr::Val, Span)>, Fail> {
    fixed_with(c, lib, crate::expr::parse)
}

/// The same, with no units: `every 4 bars`, `at bar 9`.
fn fixed_plain(c: &mut Cursor, lib: &Library) -> Result<Option<(crate::expr::Val, Span)>, Fail> {
    fixed_with(c, lib, crate::expr::parse_plain)
}

fn fixed_with(
    c: &mut Cursor,
    lib: &Library,
    read: fn(&mut Cursor) -> Result<crate::expr::Expr, Fail>,
) -> Result<Option<(crate::expr::Val, Span)>, Fail> {
    let save = c.clone();
    let e = match read(c) {
        Ok(e) => e,
        Err((s, m)) => {
            // Nothing that reads as an expression: the caller tells what
            // was expected.
            if matches!(m, Message::Expected { .. }) {
                *c = save;
                return Ok(None);
            }
            return Err((s, m));
        }
    };
    let e = lib.resolve(&e)?;
    match crate::expr::eval(&e, &crate::expr::Ctx::fixed(lib.key_or_c())) {
        Ok(v) => Ok(Some((v, e.span()))),
        Err(crate::expr::Why::Fail(s, m)) => Err((s, m)),
        Err(crate::expr::Why::Needs(_, s)) => Err((
            s,
            Message::FixedNeeded {
                builtin: c.text_of(s).to_string(),
            },
        )),
    }
}

/// A whole number written as an expression (`9`, `refrão_começa`,
/// `4 * 8`), for a bar.
fn bar_number(c: &mut Cursor, lib: &Library) -> Result<Option<(i64, Span)>, Fail> {
    match fixed_plain(c, lib)? {
        None => Ok(None),
        Some((crate::expr::Val::Num(n), s)) if n.is_integer() && n.num() >= 0 => {
            Ok(Some((n.num(), s)))
        }
        Some((got, s)) => Err((
            s,
            Message::WrongKind {
                want: crate::diag::Wanted::WholeNumber,
                got: Some(got),
            },
        )),
    }
}

/// A parameter's number: as written (`0.42`, `800 Hz`), or computed from
/// values (`forca - 0.1`), or computed at each bar line from `compasso`.
fn param_number(c: &mut Cursor, lib: &Library, fixed: bool) -> Result<Option<Value>, Fail> {
    use crate::expr::{Builtin, Ctx, Why};
    let save = c.clone();
    if let Some(v) = value(c) {
        if c.at_end() || c.looking_at("->") || c.looking_at("<->") || c.peek_keyword("over") {
            return Ok(Some(v));
        }
    }
    *c = save.clone();
    let e = match crate::expr::parse(c) {
        Ok(e) => e,
        Err((_, Message::Expected { .. })) => {
            *c = save;
            return Ok(None);
        }
        Err(f) => return Err(f),
    };
    let e = lib.resolve(&e)?;
    let span = e.span();
    let key = lib.key_or_c();
    let (val, each) = match crate::expr::eval(&e, &Ctx::fixed(key)) {
        Ok(v) => (v, None),
        Err(Why::Fail(s, m)) => return Err((s, m)),
        Err(Why::Needs(b, s)) => {
            let message = match b {
                _ if fixed => Message::FixedNeeded {
                    builtin: c.text_of(s).to_string(),
                },
                Builtin::Loop => Message::LoopWithoutRound,
                Builtin::Beat => Message::BeatOutsideBar,
                _ => Message::SectionNotYet,
            };
            if b != Builtin::Bar || fixed {
                return Err((s, message));
            }
            let at_one = Ctx {
                bar: Some(1),
                ..Ctx::fixed(key)
            };
            match crate::expr::eval(&e, &at_one) {
                Ok(v) => (v, Some(Box::new(e.clone()))),
                Err(Why::Fail(s, m)) => return Err((s, m)),
                Err(Why::Needs(b, s)) => {
                    let message = if b == Builtin::Loop {
                        Message::LoopWithoutRound
                    } else {
                        Message::BeatOutsideBar
                    };
                    return Err((s, message));
                }
            }
        }
    };
    let Some((number, unit)) = number_and_unit(val) else {
        return Err((
            span,
            Message::WrongKind {
                want: crate::diag::Wanted::Number,
                got: Some(val),
            },
        ));
    };
    Ok(Some(Value {
        number,
        unit,
        // A computed number has no knob of its own: the values it is
        // computed from have theirs.
        number_span: Span::new(span.start, span.start),
        span,
        each,
    }))
}

/// A value as a parameter reads it: its number and its unit.
pub fn number_and_unit(v: crate::expr::Val) -> Option<(f64, Option<String>)> {
    use crate::expr::Val;
    Some(match v {
        Val::Num(n) => (n.to_f64(), None),
        Val::Percent(n) => (n.to_f64(), Some("%".into())),
        Val::Quantity(n, m) => (n.to_f64(), Some(m.unit().into())),
        _ => return None,
    })
}

fn key(c: &mut Cursor) -> Result<Key, Fail> {
    let r = c.rest();
    Key::parse(r.text).ok_or((
        r.span,
        Message::UnknownKey {
            text: r.text.to_string(),
        },
    ))
}

fn tuning(c: &mut Cursor) -> Result<crate::tuning::Tuning, Fail> {
    let r = c.rest();
    crate::tuning::Tuning::parse(r.text).ok_or((
        r.span,
        Message::UnknownTuning {
            text: r.text.to_string(),
        },
    ))
}

/// `over 4 bars`, `over 6 beats`, `over 8 eighths`: the same lengths a
/// moving parameter takes.
fn over_length(c: &mut Cursor, lib: &Library) -> Result<Length, Fail> {
    if !c.keyword("over") {
        return Err(expected(c, Thing::Length, "to"));
    }
    length(c, "over", lib)
}

/// What may follow a parameter's value: `-> 4000 Hz over 4 bars`; `<->`
/// in place of the arrow goes back over the same length and starts again;
/// `back over 2 beats` goes back over another length, `loop` starts again.
fn sweep(c: &mut Cursor, lib: &Library) -> Result<Option<Sweep>, Fail> {
    let both = c.eat("<->");
    if !both && !c.eat("->") {
        return Ok(None);
    }
    let arrow = if both { "<->" } else { "->" };
    let to = param_number(c, lib, true)?.ok_or_else(|| expected(c, Thing::Value, arrow))?;
    if !c.keyword("over") {
        return Err(expected(c, Thing::Length, arrow));
    }
    let rise = length(c, "over", lib)?;
    let mut fall = both.then_some(rise);
    let mut repeat = both;
    loop {
        let save = c.clone();
        c.eat(",");
        if c.keyword("back") {
            if !c.keyword("over") {
                return Err(expected(c, Thing::Length, "back"));
            }
            fall = Some(length(c, "back over", lib)?);
        } else if c.keyword("loop") {
            repeat = true;
        } else {
            *c = save;
            break;
        }
    }
    Ok(Some(Sweep {
        to,
        rise,
        fall,
        repeat,
    }))
}

/// `4 bars`, `2 beats`, `8 eighths`, `16 sixteenths` (or `16ths`), after
/// `over`; a fraction, a value or a sum of the same unit (`passo * 3`).
fn length(c: &mut Cursor, after: &str, lib: &Library) -> Result<Length, Fail> {
    let save = c.clone();
    match fixed_value(c, lib) {
        Ok(Some((crate::expr::Val::Duration(n, unit), _))) if n > Ratio::ZERO => Ok(Length {
            count: n.to_f64(),
            unit,
        }),
        Err(f)
            if !matches!(
                f.1,
                Message::KindsMixed { .. }
                    | Message::UnitAfter { .. }
                    | Message::MissingUnit { .. }
            ) =>
        {
            Err(f)
        }
        _ => {
            *c = save;
            Err(expected(c, Thing::Length, after))
        }
    }
}

/// `once`, `uma vez`, `una vez`.
fn once(c: &mut Cursor) -> bool {
    if c.keyword("once") {
        return true;
    }
    let s = c.clone();
    let mut a = s.clone();
    a.skip_ws();
    let from = a.offset();
    if (c.word("uma") || c.word("una")) && c.word("vez") {
        let to = c.offset();
        c.heard(Span::new(from, to), "once");
        return true;
    }
    *c = s;
    false
}

/// `x3` after a name, or `3x` as people also say it.
fn times_suffix(c: &mut Cursor) -> Option<u32> {
    let save = c.clone();
    if let Some((w, _)) = c.name() {
        if let Some(n) = w.strip_prefix('x').and_then(|n| n.parse::<u32>().ok()) {
            return Some(n.max(1));
        }
    }
    *c = save.clone();
    // `×3`, as a score writes it.
    if c.eat("×") {
        if let Some((n, _)) = c.integer() {
            return Some((n as u32).max(1));
        }
    }
    *c = save.clone();
    if let Some((n, _)) = c.integer() {
        if matches!(c.name(), Some((x, _)) if x.eq_ignore_ascii_case("x")) {
            return Some((n as u32).max(1));
        }
    }
    *c = save;
    None
}

fn feel(c: &mut Cursor) -> Result<Feel, Fail> {
    let (w, _) = c.name().expect("called on a feel word");
    let w =
        crate::words::which(w, &["swing", "rubato"]).map_or_else(|| w.to_lowercase(), String::from);
    match w.as_str() {
        "swing" | "rubato" => {
            let (v, _) = c.number().ok_or_else(|| expected(c, Thing::Number, &w))?;
            c.eat("%");
            Ok(if w == "swing" {
                Feel::Swing(v)
            } else {
                Feel::Rubato(v)
            })
        }
        _ => {
            let ms = match c.number() {
                Some((v, _)) => {
                    c.keyword("ms");
                    v
                }
                None => 10.0,
            };
            Ok(Feel::Humanize(ms))
        }
    }
}

/// `synth.saw -> lowpass -> reverb`
fn chain(c: &mut Cursor) -> Result<Vec<Name>, Fail> {
    let mut units = Vec::new();
    loop {
        let (p, s) = c.path().ok_or_else(|| expected(c, Thing::Name, "->"))?;
        units.push(name(&p.join("."), s));
        if !c.eat("->") {
            break;
        }
    }
    if !c.at_end() {
        let r = c.rest();
        return Err((
            r.span,
            Message::Unexpected {
                text: r.text.to_string(),
            },
        ));
    }
    Ok(units)
}

/// A number with an optional unit.
fn value(c: &mut Cursor) -> Option<Value> {
    let (number, number_span) = c.number()?;
    let mut span = number_span;
    let mut unit = None;
    if c.eat("%") {
        unit = Some("%".to_string());
        span = c.span_from(number_span.start);
    } else {
        let save = c.clone();
        match c.name() {
            // `0.2 -> 0.8 over 4 bars`: `over` is no unit.
            Some((u, us)) if !crate::words::is(u, "over") => {
                unit = Some(u.to_string());
                span = span.join(us);
            }
            _ => *c = save,
        }
    }
    Some(Value {
        each: None,
        number,
        unit,
        number_span,
        span,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn one(src: &str) -> Stmt {
        let (ast, d) = parse(src);
        assert!(d.is_empty(), "{src}: {d:?}");
        assert_eq!(ast.stmts.len(), 1, "{src}");
        ast.stmts.into_iter().next().unwrap()
    }

    fn fails(src: &str) -> Message {
        let (_, d) = parse(src);
        assert!(!d.is_empty(), "{src} should fail");
        d[0].message.clone()
    }

    #[test]
    fn the_frame_of_the_piece() {
        assert_eq!(one("meter: 4/4").kind, StmtKind::Meter(Meter::COMMON));
        assert_eq!(one("tempo: 96").kind, StmtKind::Tempo(96.0));
        assert_eq!(
            one("key: A minor").kind,
            StmtKind::Key(Key {
                tonic: 9,
                minor: true
            })
        );
        assert_eq!(one("pickup: beat 4").kind, StmtKind::Pickup(4));
        assert_eq!(one("seed 7").kind, StmtKind::Seed(Seed::Fixed(7)));
        assert_eq!(one("seed: 7").kind, StmtKind::Seed(Seed::Fixed(7)));
        assert_eq!(one("seed random").kind, StmtKind::Seed(Seed::Random));
        let StmtKind::Form(f, false) = one("form: intro verse x2 chorus").kind else {
            panic!()
        };
        assert_eq!(f.len(), 3);
        assert_eq!(f[1].times, 2);
        for once in ["once", "uma vez", "una vez"] {
            let StmtKind::Form(f, true) = one(&format!("form: intro verse x2 chorus {once}")).kind
            else {
                panic!("{once}")
            };
            assert_eq!(f.len(), 3);
        }
        assert_eq!(
            fails("meter: 4/5"),
            Message::BadMeter { text: "4/5".into() }
        );
        assert_eq!(fails("tempo: 900"), Message::TempoOutOfRange { bpm: 900.0 });
    }

    #[test]
    fn lines_by_name_and_part() {
        let s = one("bass = | a2 _ e2 _ | f2 _ c3 _ |");
        let StmtKind::Line(l) = s.kind else { panic!() };
        assert_eq!(l.kind, LineKind::Pitched);
        assert_eq!(l.bars.len(), 2);

        let (ast, d) = parse("drums {\n  hh = cc cc co cc\n  kick = b - b -\n}");
        assert!(d.is_empty());
        assert_eq!(ast.stmts[1].part.as_ref().unwrap().text, "drums");
        let StmtKind::Line(l) = &ast.stmts[1].kind else {
            panic!()
        };
        assert_eq!(l.kind, LineKind::Drums);

        let (ast, d) = parse("guitar {\n chords = | Am | F |\n strum = D du -u du\n}");
        assert!(d.is_empty());
        let StmtKind::Line(l) = &ast.stmts[0].kind else {
            panic!()
        };
        assert_eq!(l.kind, LineKind::Chords);
        let StmtKind::Line(l) = &ast.stmts[1].kind else {
            panic!()
        };
        assert_eq!(l.kind, LineKind::Strum);
    }

    #[test]
    fn scheduled_changes() {
        let s = one("at bar 30: tempo 130");
        assert!(matches!(s.when, When::AtBar(30, _)));
        assert_eq!(s.kind, StmtKind::TempoChange(TempoChange::Set(130.0)));
        assert_eq!(
            one("rit to 80 over 2 bars").kind,
            StmtKind::TempoChange(TempoChange::Ramp {
                from: None,
                to: 80.0,
                length: Length {
                    count: 2.0,
                    unit: TimeUnit::Bars
                }
            })
        );
        assert_eq!(
            one("tempo 120 -> 140 over 4 bars").kind,
            StmtKind::TempoChange(TempoChange::Ramp {
                from: Some(120.0),
                to: 140.0,
                length: Length {
                    count: 4.0,
                    unit: TimeUnit::Bars
                }
            })
        );
        assert_eq!(
            one("a tempo").kind,
            StmtKind::TempoChange(TempoChange::ATempo)
        );
        assert_eq!(
            one("tempo primo").kind,
            StmtKind::TempoChange(TempoChange::Primo)
        );
        assert_eq!(
            one("at bar 17: meter 7/8").kind,
            StmtKind::MeterChange(Meter::parse("7/8").unwrap())
        );
        let s = one("every 8 bars, first: add crash");
        assert!(matches!(
            s.when,
            When::Every {
                bars: 8,
                first: true,
                ..
            }
        ));
        let s = one("every 4 bars: play fill");
        assert!(matches!(
            s.when,
            When::Every {
                bars: 4,
                first: false,
                ..
            }
        ));
        let StmtKind::Play { entries: p, once } = one("play groove x3, fill").kind else {
            panic!()
        };
        assert!(!once);
        assert!(matches!(
            one("now: play fill once").kind,
            StmtKind::Play { once: true, .. }
        ));
        assert!(matches!(
            one("add crash once").kind,
            StmtKind::Add { once: true, .. }
        ));
        assert_eq!((p[0].pattern.text.as_str(), p[0].times), ("groove", 3));
        assert_eq!((p[1].pattern.text.as_str(), p[1].times), ("fill", 1));
        assert!(matches!(one("now: play fill").when, When::Now));
        assert_eq!(fails("at bar 0: play fill"), Message::BarZero);
    }

    #[test]
    fn parameters_chains_and_part_commands() {
        let StmtKind::Param { path, value, .. } = one("bass.reverb.mix = 0.42").kind else {
            panic!()
        };
        assert_eq!(path.len(), 3);
        assert_eq!(value.number, 0.42);
        let src = "lowpass.cutoff = 800 Hz";
        let StmtKind::Param { value, .. } = one(src).kind else {
            panic!()
        };
        assert_eq!(value.unit.as_deref(), Some("Hz"));
        assert_eq!(&src[value.number_span.start..value.number_span.end], "800");

        let StmtKind::Chain { target, units } = one("bass: synth.saw -> lowpass -> reverb").kind
        else {
            panic!()
        };
        assert_eq!(target.unwrap().text, "bass");
        assert_eq!(units.len(), 3);
        assert_eq!(units[0].text, "synth.saw");

        assert!(matches!(
            one("piano: mf").kind,
            StmtKind::Level {
                dynamic: Dyn::Mf,
                ..
            }
        ));
        assert!(matches!(
            one("piano: cresc to ff over 4 bars").kind,
            StmtKind::LevelRamp {
                to: LevelTarget::Dynamic(Dyn::Ff),
                length: Length { count: 4.0, .. },
                ..
            }
        ));
        assert!(matches!(
            one("all: fade out over 8 bars").kind,
            StmtKind::LevelRamp {
                to: LevelTarget::Silence,
                length: Length { count: 8.0, .. },
                ..
            }
        ));
        assert!(matches!(
            one("piano: rubato 10%").kind,
            StmtKind::Feel {
                feel: Feel::Rubato(10.0),
                ..
            }
        ));
        assert!(matches!(
            one("swing 60%").kind,
            StmtKind::Feel {
                feel: Feel::Swing(60.0),
                ..
            }
        ));
        assert!(matches!(
            one("humanize").kind,
            StmtKind::Feel {
                feel: Feel::Humanize(_),
                ..
            }
        ));
        assert!(matches!(
            one("humanize 5 ms").kind,
            StmtKind::Feel {
                feel: Feel::Humanize(5.0),
                ..
            }
        ));
    }

    #[test]
    fn transformations() {
        let StmtKind::Transform { target, transform } = one("hh.rotate 1").kind else {
            panic!()
        };
        assert_eq!(target.text, "hh");
        assert_eq!(transform, Transform::Rotate(1));
        assert!(matches!(
            one("bass.transpose +12 st").kind,
            StmtKind::Transform {
                transform: Transform::Transpose(12),
                ..
            }
        ));
        assert!(matches!(
            one("hh.density 50%").kind,
            StmtKind::Transform {
                transform: Transform::Density(50.0),
                ..
            }
        ));
        assert!(matches!(
            one("melody.retrograde").kind,
            StmtKind::Transform {
                transform: Transform::Retrograde,
                ..
            }
        ));
    }

    #[test]
    fn patterns_and_sections() {
        let (ast, d) = parse("pattern groove {\n  hh = cc cc co cc\n}\nplay groove");
        assert!(d.is_empty());
        assert_eq!(ast.stmts[0].scope, Scope::Pattern("groove".into()));
        let (ast, d) = parse("section verse { bass = | a2 _ e2 _ | }");
        assert!(d.is_empty());
        assert_eq!(ast.stmts[0].scope, Scope::Section("verse".into()));
    }

    #[test]
    fn unknown_lines() {
        assert_eq!(fails("hello world"), Message::UnknownLine);
        assert_eq!(fails("123"), Message::UnknownLine);
    }
}
