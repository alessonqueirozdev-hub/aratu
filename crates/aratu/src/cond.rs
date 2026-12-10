// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Alesson Lucas Oliveira de Queiroz. Terms: LICENSE and NOTICE.md.
//! Conditions (phase 3): `se volta == 4:`, `se compasso mod 8 == 1 e acaso
//! 50%:`, `se seção == refrão {`, `se par(volta):`.
//!
//! A condition is computed where it is used, at each bar line (or beat),
//! from the bar, the round, the section and the seed, in a few steps: it
//! has no loop of its own, so it always ends.

use crate::diag::Message;
use crate::expr::{self, Builtin, Ctx, Expr, Fail, Val, Why};
use crate::lex::Cursor;
use crate::motifs::Library;
use crate::span::Span;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cmp {
    Eq,
    Ne,
    Lt,
    Gt,
    Le,
    Ge,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Cond {
    Cmp(Cmp, Expr, Expr, Span),
    /// `seção == refrão` (true) or `seção != refrão` (false).
    Section(bool, String, Span),
    /// `acaso 50%`: true that often, drawn from the seed, keyed by where
    /// the condition is written (its text), never by its byte offset.
    Chance(f64, u64),
    /// `par(volta)` (true), `ímpar(volta)` (false).
    Even(bool, Expr, Span),
    Not(Box<Cond>),
    And(Box<Cond>, Box<Cond>),
    Or(Box<Cond>, Box<Cond>),
}

impl Cond {
    pub fn and(self, other: Cond) -> Cond {
        Cond::And(Box::new(self), Box::new(other))
    }

    pub fn negate(self) -> Cond {
        Cond::Not(Box::new(self))
    }

    /// The first built-in it reads.
    pub fn builtin(&self) -> Option<(Builtin, Span)> {
        match self {
            Cond::Cmp(_, a, b, _) => a.builtin().or_else(|| b.builtin()),
            Cond::Section(_, _, s) => Some((Builtin::Section, *s)),
            Cond::Chance(..) => None,
            Cond::Even(_, e, _) => e.builtin(),
            Cond::Not(c) => c.builtin(),
            Cond::And(a, b) | Cond::Or(a, b) => a.builtin().or_else(|| b.builtin()),
        }
    }

    /// Every built-in it reads.
    pub fn builtins(&self) -> Vec<(Builtin, Span)> {
        let mut out = Vec::new();
        fn walk(e: &Expr, out: &mut Vec<(Builtin, Span)>) {
            match e {
                Expr::Builtin(b, s) => out.push((*b, *s)),
                Expr::Unit(x, _, _) | Expr::Neg(x, _) => walk(x, out),
                Expr::Bin(_, a, b, _) => {
                    walk(a, out);
                    walk(b, out);
                }
                _ => {}
            }
        }
        fn go(c: &Cond, out: &mut Vec<(Builtin, Span)>) {
            match c {
                Cond::Cmp(_, a, b, _) => {
                    walk(a, out);
                    walk(b, out);
                }
                Cond::Section(_, _, s) => out.push((Builtin::Section, *s)),
                Cond::Chance(..) => {}
                Cond::Even(_, e, _) => walk(e, out),
                Cond::Not(c) => go(c, out),
                Cond::And(a, b) | Cond::Or(a, b) => {
                    go(a, out);
                    go(b, out);
                }
            }
        }
        go(self, &mut out);
        out
    }
}

/// Where a condition is computed: the values of the built-ins, the
/// section playing, and a draw of chance for a key.
pub struct Here<'a> {
    pub x: Ctx,
    pub section: Option<&'a str>,
    pub draw: &'a dyn Fn(u64) -> f64,
}

/// The key chance is drawn by for a condition: a hash of its text with
/// each keyword written the Portuguese way, so the same condition in
/// another language (`azar 30%`, `chance 30%`) draws the same, and a
/// Portuguese condition keeps the key it always had.
pub fn key(text: &str) -> u64 {
    const PLACE: &[&str] = &[
        "and",
        "or",
        "not",
        "chance",
        "even",
        "odd",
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
    ];
    let mut out = String::with_capacity(text.len());
    let mut word = String::new();
    let flush = |word: &mut String, out: &mut String| {
        if word.is_empty() {
            return;
        }
        let pt = |k: &str| crate::translate::spelling(k, crate::diag::Lang::Pt);
        let canon = match crate::words::builtin(word) {
            Some(b) => pt(&format!("builtin:{b}")),
            None => crate::words::which(word, PLACE).and_then(pt),
        };
        out.push_str(canon.unwrap_or(word));
        word.clear();
    };
    for ch in text.chars() {
        if ch.is_alphanumeric() || ch == '_' {
            word.push(ch);
        } else {
            flush(&mut word, &mut out);
            out.push(ch);
        }
    }
    flush(&mut word, &mut out);
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in out.bytes() {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    h
}

/// Reads a condition, as far as it goes (up to `:` or `{`).
pub fn parse(c: &mut Cursor, lib: &Library, key: u64) -> Result<Cond, Fail> {
    let mut chances = 0u64;
    c.skip_ws();
    let start = c.offset();
    let cond = or(c, lib, key, &mut chances)?;
    crate::level::saw(
        Span::new(start, c.offset().max(start)),
        crate::level::Feature::Decision,
    );
    Ok(cond)
}

fn or(c: &mut Cursor, lib: &Library, key: u64, n: &mut u64) -> Result<Cond, Fail> {
    let mut left = and(c, lib, key, n)?;
    while c.keyword("or") {
        let right = and(c, lib, key, n)?;
        left = Cond::Or(Box::new(left), Box::new(right));
    }
    Ok(left)
}

fn and(c: &mut Cursor, lib: &Library, key: u64, n: &mut u64) -> Result<Cond, Fail> {
    let mut left = not(c, lib, key, n, 0)?;
    while c.keyword("and") {
        let right = not(c, lib, key, n, 0)?;
        left = Cond::And(Box::new(left), Box::new(right));
    }
    Ok(left)
}

fn not(c: &mut Cursor, lib: &Library, key: u64, n: &mut u64, depth: u8) -> Result<Cond, Fail> {
    if depth > 32 {
        let at = c.offset();
        return Err((
            Span::new(at, at + 1),
            Message::TooBig {
                text: String::new(),
            },
        ));
    }
    if c.keyword("not") {
        return Ok(not(c, lib, key, n, depth + 1)?.negate());
    }
    // `(a ou b) e c`: brackets around a condition; when what is inside is
    // not one, it is a sum (`(volta - 1) mod 4 == 0`).
    if c.looking_at("(") {
        let save = c.clone();
        c.eat("(");
        if let Ok(inner) = or(c, lib, key, n) {
            if c.eat(")") && !next_is_operator(c) {
                return Ok(inner);
            }
        }
        *c = save;
    }
    atom(c, lib, key, n)
}

/// Whether a sum goes on after brackets: `(volta - 1) mod 4`.
fn next_is_operator(c: &mut Cursor) -> bool {
    let mut t = c.clone();
    ["+", "-", "*", "/", "==", "!=", "<", ">", "="]
        .iter()
        .any(|o| t.looking_at(o))
        || t.word("mod")
}

fn atom(c: &mut Cursor, lib: &Library, key: u64, n: &mut u64) -> Result<Cond, Fail> {
    c.skip_ws();
    let start = c.offset();
    // `acaso 50%`
    if c.keyword("chance") {
        let e = expr::parse(c)?;
        let e = lib.resolve(&e)?;
        let p = match expr::eval(&e, &Ctx::fixed(lib.key_or_c())) {
            Ok(Val::Percent(p)) => p.to_f64() / 100.0,
            Ok(Val::Num(p)) if p.to_f64() <= 1.0 => p.to_f64(),
            Err(Why::Fail(s, m)) => return Err((s, m)),
            _ => return Err((e.span(), Message::ChancePercent)),
        };
        if !(0.0..=1.0).contains(&p) {
            return Err((e.span(), Message::ChancePercent));
        }
        *n += 1;
        return Ok(Cond::Chance(p, key ^ (*n << 48)));
    }
    // `par(volta)`, `ímpar(compasso)`
    for (word, even) in [("even", true), ("odd", false)] {
        let save = c.clone();
        if c.keyword(word) && c.peek_here() == Some('(') {
            c.eat("(");
            let e = lib.resolve(&expr::parse(c)?)?;
            if !c.eat(")") {
                return Err((Span::new(start, c.offset()), Message::NotACondition));
            }
            return Ok(Cond::Even(even, e, Span::new(start, c.offset())));
        }
        *c = save;
    }
    let left = match expr::parse(c) {
        Ok(e) => e,
        Err((s, Message::Expected { .. })) => return Err((s, Message::NotACondition)),
        Err(f) => return Err(f),
    };
    let op = if c.eat("==") {
        Cmp::Eq
    } else if c.eat("!=") {
        Cmp::Ne
    } else if c.eat("<=") {
        Cmp::Le
    } else if c.eat(">=") {
        Cmp::Ge
    } else if c.eat("<") {
        Cmp::Lt
    } else if c.eat(">") {
        Cmp::Gt
    } else if c.looking_at("=") {
        return Err((left.span(), Message::SingleEquals));
    } else {
        return Err((left.span(), Message::NotACondition));
    };
    // `seção == refrão`: the name of a section of the form.
    if let Expr::Builtin(Builtin::Section, s) = left {
        let Some((name, ns)) = c.name() else {
            return Err((s, Message::NotACondition));
        };
        let known = lib.taken.get(name) == Some(&crate::diag::Used::Section);
        if !known {
            let sections = lib
                .taken
                .iter()
                .filter(|(_, u)| **u == crate::diag::Used::Section)
                .map(|(n, _)| n.as_str());
            return Err((
                ns,
                Message::NoSuchSection {
                    name: name.to_string(),
                    closest: crate::suggest::closest(name, sections).map(String::from),
                },
            ));
        }
        let eq = match op {
            Cmp::Eq => true,
            Cmp::Ne => false,
            _ => return Err((s.join(ns), Message::SectionOrder)),
        };
        return Ok(Cond::Section(eq, name.to_string(), s.join(ns)));
    }
    let right = expr::parse(c)?;
    let span = left.span().join(right.span());
    Ok(Cond::Cmp(
        op,
        lib.resolve(&left)?,
        lib.resolve(&right)?,
        span,
    ))
}

/// Computes a condition.
pub fn eval(cond: &Cond, here: &Here) -> Result<bool, Why> {
    Ok(match cond {
        Cond::Not(c) => !eval(c, here)?,
        Cond::And(a, b) => eval(a, here)? && eval(b, here)?,
        Cond::Or(a, b) => eval(a, here)? || eval(b, here)?,
        Cond::Chance(p, key) => (here.draw)(*key) < *p,
        Cond::Section(eq, name, s) => match here.section {
            Some(now) => (now == name) == *eq,
            None if here.x.bar.is_none() => return Err(Why::Needs(Builtin::Section, *s)),
            None => !*eq,
        },
        Cond::Even(even, e, s) => match expr::eval(e, &here.x)? {
            Val::Num(n) if n.is_integer() => (n.num().rem_euclid(2) == 0) == *even,
            got => return Err(Why::Fail(*s, Message::ParityWhole { got })),
        },
        Cond::Cmp(op, a, b, s) => {
            let (x, y) = (expr::eval(a, &here.x)?, expr::eval(b, &here.x)?);
            let order =
                compare(x, y).ok_or(Why::Fail(*s, Message::CompareKinds { left: x, right: y }))?;
            use std::cmp::Ordering::*;
            match op {
                Cmp::Eq => order == Equal,
                Cmp::Ne => order != Equal,
                Cmp::Lt => order == Less,
                Cmp::Gt => order == Greater,
                Cmp::Le => order != Greater,
                Cmp::Ge => order != Less,
            }
        }
    })
}

/// Two values of one kind, in order: numbers, notes (by pitch), lengths of
/// one unit, quantities of one measure, percentages.
fn compare(x: Val, y: Val) -> Option<std::cmp::Ordering> {
    use Val::*;
    Some(match (x, y) {
        (Num(a), Num(b)) | (Semitones(a), Semitones(b)) | (Degrees(a), Degrees(b)) => a.cmp(&b),
        (Percent(a), Percent(b)) => a.cmp(&b),
        (Note(a), Note(b)) => a.cmp(&b),
        (Duration(a, u), Duration(b, v)) if u == v => a.cmp(&b),
        (Quantity(a, u), Quantity(b, v)) if u == v => a.cmp(&b),
        _ => return None,
    })
}

/// Checks a condition's kinds where it is written, as if at bar 1 of
/// round 1 in no section; what reads a built-in it cannot have is told.
pub fn check(cond: &Cond, lib: &Library) -> Result<(), Fail> {
    let never = |_: u64| 0.5;
    let here = Here {
        x: Ctx {
            bar: Some(1),
            round: Some(1),
            beat: Some(1),
            ..Ctx::fixed(lib.key_or_c())
        },
        section: Some(""),
        draw: &never,
    };
    match eval(cond, &here) {
        Ok(_) => Ok(()),
        Err(Why::Fail(s, m)) => Err((s, m)),
        Err(Why::Needs(_, s)) => Err((s, Message::NotACondition)),
    }
}
