// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Alesson Lucas Oliveira de Queiroz. Terms: LICENSE and NOTICE.md.
//! Values and the arithmetic on them: `seja raiz = lá2`, `raiz + 2`,
//! `passo * 3`, `200 Hz * (compasso mod 4 + 1)`.
//!
//! An expression is read once, when the text is read. One that reads no
//! built-in is computed then, and every mistake in it is told before
//! anything plays. One that reads `compasso`, `volta` or `tempo` is kept and
//! computed by the scheduler for each bar (or each beat), in a few steps:
//! there are no calls and no loops, so it always ends.
//!
//! Numbers are exact fractions: `1/3` is a third. Arithmetic that would not
//! fit is told as a mistake, never wrapped or rounded.

use std::collections::HashMap;

use crate::ast::TimeUnit;
use crate::diag::{Message, Thing};
use crate::lex::Cursor;
use crate::ratio::Ratio;
use crate::span::Span;
use crate::theory::{Key, accidentals, note_name};

/// What a step can fail with: a message at a place.
pub type Fail = (Span, Message);

/// A value the piece reads as it plays.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Builtin {
    /// `compasso`: the bar being played, from 1.
    Bar,
    /// `volta`: which time round the line, pattern or section is in, from 1.
    Loop,
    /// `tempo` (the beat): the beat of the bar where the symbol starts.
    Beat,
    /// `seção`: the section of the form; compared only from phase 3.
    Section,
}

impl Builtin {
    fn named(word: &str) -> Option<Builtin> {
        Some(match crate::words::builtin(word)? {
            "bar" => Builtin::Bar,
            "loop" => Builtin::Loop,
            "beat" => Builtin::Beat,
            _ => Builtin::Section,
        })
    }

    /// Its English name, as messages and tests name it.
    pub fn name(self) -> &'static str {
        match self {
            Builtin::Bar => "bar",
            Builtin::Loop => "loop",
            Builtin::Beat => "beat",
            Builtin::Section => "section",
        }
    }
}

/// A unit written after a value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unit {
    Time(TimeUnit),
    /// `st`: semitones.
    St,
    /// `graus`: degrees of the key.
    Degrees,
    Percent,
    Hz,
    KHz,
    Ms,
    S,
    Db,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Op {
    Add,
    Sub,
    Mul,
    Div,
    Mod,
}

/// An expression as written.
#[derive(Clone, Debug, PartialEq)]
pub enum Expr {
    Num(Ratio, Span),
    /// A note with its octave, as a MIDI number.
    Note(i32, Span),
    /// A value's name, until it is replaced by what the value holds.
    Name(String, Span),
    Builtin(Builtin, Span),
    Unit(Box<Expr>, Unit, Span),
    Neg(Box<Expr>, Span),
    Bin(Op, Box<Expr>, Box<Expr>, Span),
}

impl Expr {
    pub fn span(&self) -> Span {
        match self {
            Expr::Num(_, s)
            | Expr::Note(_, s)
            | Expr::Name(_, s)
            | Expr::Builtin(_, s)
            | Expr::Unit(_, _, s)
            | Expr::Neg(_, s)
            | Expr::Bin(_, _, _, s) => *s,
        }
    }

    /// The first built-in it reads, if any.
    pub fn builtin(&self) -> Option<(Builtin, Span)> {
        match self {
            Expr::Builtin(b, s) => Some((*b, *s)),
            Expr::Num(..) | Expr::Note(..) | Expr::Name(..) => None,
            Expr::Unit(e, _, _) | Expr::Neg(e, _) => e.builtin(),
            Expr::Bin(_, a, b, _) => a.builtin().or_else(|| b.builtin()),
        }
    }

    /// A plain number as written, maybe with a unit: what a knob can turn.
    pub fn literal(&self) -> Option<(Ratio, Span)> {
        match self {
            Expr::Num(n, s) => Some((*n, *s)),
            Expr::Unit(e, _, _) => e.literal(),
            _ => None,
        }
    }
}

/// What an expression gives.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Val {
    Num(Ratio),
    /// A MIDI note.
    Note(i32),
    Semitones(Ratio),
    Degrees(Ratio),
    Duration(Ratio, TimeUnit),
    /// A frequency in Hz, a time in ms, a level in dB.
    Quantity(Ratio, Measure),
    Percent(Ratio),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Measure {
    Hz,
    Ms,
    Db,
}

impl Measure {
    pub fn unit(self) -> &'static str {
        match self {
            Measure::Hz => "Hz",
            Measure::Ms => "ms",
            Measure::Db => "dB",
        }
    }
}

/// What a built-in is worth where an expression is computed; `None` where
/// it has no value.
#[derive(Clone, Copy, Debug)]
pub struct Ctx {
    pub key: Key,
    pub bar: Option<i64>,
    pub round: Option<i64>,
    pub beat: Option<i64>,
}

impl Ctx {
    /// Where nothing changes: when the text is read.
    pub fn fixed(key: Key) -> Ctx {
        Ctx {
            key,
            bar: None,
            round: None,
            beat: None,
        }
    }
}

/// Why an expression could not be computed.
#[derive(Clone, Debug, PartialEq)]
pub enum Why {
    /// It reads a built-in that has no value here.
    Needs(Builtin, Span),
    Fail(Span, Message),
}

fn fail<T>(span: Span, message: Message) -> Result<T, Why> {
    Err(Why::Fail(span, message))
}

// ---- Reading -------------------------------------------------------------

/// Reads an expression, as far as it goes; what follows is the caller's.
pub fn parse(c: &mut Cursor) -> Result<Expr, Fail> {
    sum(c, &mut Reading::new(true))
}

/// Reads an expression with no units, where a word after a number is the
/// statement's own: `every 4 bars`, `at bar 9 beat 3`.
pub fn parse_plain(c: &mut Cursor) -> Result<Expr, Fail> {
    sum(c, &mut Reading::new(false))
}

/// How deep and how long an expression may be: enough for any sum a
/// musician writes, and a bound so that reading and computing it always end
/// quickly, whatever is typed.
const MAX_DEPTH: u8 = 32;
const MAX_PARTS: u32 = 256;

struct Reading {
    units: bool,
    depth: u8,
    parts: u32,
}

impl Reading {
    fn new(units: bool) -> Reading {
        Reading {
            units,
            depth: 0,
            parts: 0,
        }
    }

    /// One more part, told when there are too many.
    fn grow(&mut self, c: &Cursor) -> Result<(), Fail> {
        self.parts += 1;
        if self.parts > MAX_PARTS || self.depth > MAX_DEPTH {
            let at = c.offset();
            return Err((
                Span::new(at.saturating_sub(1), at),
                Message::TooBig {
                    text: String::new(),
                },
            ));
        }
        Ok(())
    }
}

fn sum(c: &mut Cursor, r: &mut Reading) -> Result<Expr, Fail> {
    let mut left = term(c, r)?;
    loop {
        let save = c.clone();
        let op = if c.looking_at("->") {
            None
        } else if c.eat("+") {
            Some(Op::Add)
        } else if c.eat("-") {
            Some(Op::Sub)
        } else {
            None
        };
        let Some(op) = op else {
            *c = save;
            return Ok(left);
        };
        r.grow(c)?;
        let right = term(c, r)?;
        let span = left.span().join(right.span());
        crate::level::saw(span, crate::level::Feature::Arithmetic);
        left = Expr::Bin(op, Box::new(left), Box::new(right), span);
    }
}

fn term(c: &mut Cursor, r: &mut Reading) -> Result<Expr, Fail> {
    let mut left = unary(c, r)?;
    loop {
        let save = c.clone();
        let op = if c.eat("*") {
            Some(Op::Mul)
        } else if c.eat("/") {
            Some(Op::Div)
        } else if c.word("mod") {
            Some(Op::Mod)
        } else {
            None
        };
        let Some(op) = op else {
            *c = save;
            return Ok(left);
        };
        r.grow(c)?;
        let right = unary(c, r)?;
        let span = left.span().join(right.span());
        crate::level::saw(span, crate::level::Feature::Arithmetic);
        left = Expr::Bin(op, Box::new(left), Box::new(right), span);
    }
}

fn unary(c: &mut Cursor, r: &mut Reading) -> Result<Expr, Fail> {
    c.skip_ws();
    let start = c.offset();
    if !c.looking_at("->") && c.eat("-") {
        r.depth += 1;
        r.grow(c)?;
        let e = unary(c, r)?;
        r.depth -= 1;
        let span = Span::new(start, e.span().end);
        return Ok(Expr::Neg(Box::new(e), span));
    }
    if c.eat("+") {
        r.depth += 1;
        r.grow(c)?;
        let e = unary(c, r);
        r.depth -= 1;
        return e;
    }
    let e = primary(c, r)?;
    if !r.units {
        return Ok(e);
    }
    Ok(match unit(c) {
        Some((u, us)) => {
            let span = e.span().join(us);
            Expr::Unit(Box::new(e), u, span)
        }
        None => e,
    })
}

/// A number as written, exactly: `0.42` is 42/100.
fn exact(text: &str) -> Option<Ratio> {
    let (whole, frac) = text.split_once('.').unwrap_or((text, ""));
    if whole.len() + frac.len() > 15 {
        return None;
    }
    let digits: i64 = format!("{whole}{frac}").parse().ok()?;
    Some(Ratio::new(digits, 10i64.checked_pow(frac.len() as u32)?))
}

fn primary(c: &mut Cursor, r: &mut Reading) -> Result<Expr, Fail> {
    c.skip_ws();
    let start = c.offset();
    match c.peek() {
        Some('(') => {
            c.eat("(");
            r.depth += 1;
            r.grow(c)?;
            let e = sum(c, r)?;
            r.depth -= 1;
            if !c.eat(")") {
                return Err(expected(c, Thing::Value, "("));
            }
            Ok(match e {
                // Parentheses keep the span of what is inside them, widened.
                Expr::Num(n, _) => Expr::Num(n, Span::new(start, c.offset())),
                other => other,
            })
        }
        Some(ch) if ch.is_ascii_digit() => {
            let digits = c.take_while_here(|x| x.is_ascii_digit() || x == '.');
            let digits = digits.trim_end_matches('.');
            let span = Span::new(start, start + digits.len());
            match exact(digits) {
                Some(n) => Ok(Expr::Num(n, span)),
                None => Err((
                    span,
                    Message::TooBig {
                        text: digits.to_string(),
                    },
                )),
            }
        }
        Some(_) => {
            let Some((word, ws)) = c.name() else {
                return Err(expected(c, Thing::Value, ""));
            };
            // `fá#3`: a note's sharps after its name.
            let sharps = c.take_while_here(|x| matches!(x, '#' | '♯' | '♭'));
            let octave = if sharps.is_empty() {
                ""
            } else {
                c.take_while_here(|x| x.is_ascii_digit())
            };
            let span = Span::new(ws.start, c.offset());
            let written = format!("{word}{sharps}{octave}");
            if crate::parse::spelt_like_a_note(&written) {
                return note(&written, span);
            }
            if !sharps.is_empty() {
                return Err((span, Message::UnknownNote { text: written }));
            }
            // `baixo.volume`: a parameter, which a sum cannot read yet.
            if c.peek_here() == Some('.') {
                let rest = c.take_while_here(|x| x == '.' || x.is_alphanumeric() || x == '_');
                if rest.len() > 1 {
                    return Err((
                        Span::new(ws.start, c.offset()),
                        Message::ParamInExpression {
                            path: format!("{word}{rest}"),
                        },
                    ));
                }
            }
            if let Some(b) = Builtin::named(word) {
                c.heard(span, &format!("builtin:{}", b.name()));
                crate::level::saw(span, crate::level::Feature::Builtin);
                return Ok(Expr::Builtin(b, span));
            }
            Ok(Expr::Name(word.to_string(), span))
        }
        None => Err(expected(c, Thing::Value, "")),
    }
}

/// A note in a value: it needs its octave.
fn note(written: &str, span: Span) -> Result<Expr, Fail> {
    let Some((pc, _, len)) = note_name(written) else {
        return Err((
            span,
            Message::UnknownNote {
                text: written.to_string(),
            },
        ));
    };
    let (acc, alen) = accidentals(&written[len..]);
    let octave = &written[len + alen..];
    let Ok(octave) = octave.parse::<i32>() else {
        return Err((
            span,
            Message::NoteWithoutOctave {
                note: written.to_string(),
            },
        ));
    };
    Ok(Expr::Note(12 * (octave + 1) + pc + acc, span))
}

/// A unit after a value: `2 tempos`, `3 st`, `50%`, `300 Hz`, `4 16ths`.
fn unit(c: &mut Cursor) -> Option<(Unit, Span)> {
    let save = c.clone();
    c.skip_ws();
    let start = c.offset();
    if c.eat("%") {
        return Some((Unit::Percent, Span::new(start, c.offset())));
    }
    // `16ths`, `8ths`
    if let Some((n, _)) = c.integer() {
        let suffix = c.take_while_here(|x| x.is_ascii_alphabetic());
        if matches!(suffix, "ths" | "th") && matches!(n, 8 | 16) {
            let u = if n == 8 {
                TimeUnit::Eighths
            } else {
                TimeUnit::Sixteenths
            };
            return Some((Unit::Time(u), Span::new(start, c.offset())));
        }
        *c = save;
        return None;
    }
    let Some((w, ws)) = c.name() else {
        *c = save;
        return None;
    };
    let time = crate::words::which(
        w,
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
    );
    if let Some(k) = time {
        c.heard(ws, k);
    }
    let u = match time {
        Some("bar" | "bars") => Unit::Time(TimeUnit::Bars),
        Some("beat" | "beats") => Unit::Time(TimeUnit::Beats),
        Some("eighth" | "eighths") => Unit::Time(TimeUnit::Eighths),
        Some("sixteenth" | "sixteenths") => Unit::Time(TimeUnit::Sixteenths),
        Some(_) => Unit::Degrees,
        None => match w {
            "st" => Unit::St,
            "Hz" | "hz" => Unit::Hz,
            "kHz" | "khz" => Unit::KHz,
            "ms" => Unit::Ms,
            "s" => Unit::S,
            "dB" | "db" => Unit::Db,
            _ => {
                *c = save;
                return None;
            }
        },
    };
    Some((u, ws))
}

fn expected(c: &mut Cursor, what: Thing, after: &str) -> Fail {
    let at = c.offset();
    let rest = c.clone().rest();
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

// ---- Names ---------------------------------------------------------------

/// Replaces every value's name by what it holds, so that an expression
/// needs nothing but itself (and the built-ins) to be computed. A value that
/// reaches itself is told with the names it goes through.
pub fn resolve(e: &Expr, values: &HashMap<String, Expr>) -> Result<Expr, Fail> {
    resolve_in(e, values, &mut Vec::new())
}

fn resolve_in(
    e: &Expr,
    values: &HashMap<String, Expr>,
    path: &mut Vec<String>,
) -> Result<Expr, Fail> {
    Ok(match e {
        Expr::Name(n, s) => {
            if path.contains(n) {
                let mut names = path.clone();
                names.push(n.clone());
                return Err((
                    *s,
                    Message::ValueCycle {
                        names: names.join(" → "),
                    },
                ));
            }
            let Some(v) = values.get(n) else {
                return Err((
                    *s,
                    Message::UnknownValue {
                        name: n.clone(),
                        closest: crate::suggest::closest(n, values.keys().map(String::as_str))
                            .map(String::from),
                    },
                ));
            };
            // A chain of values too long to follow is told, as a circle is.
            if path.len() >= usize::from(MAX_DEPTH) {
                return Err((
                    *s,
                    Message::TooBig {
                        text: String::new(),
                    },
                ));
            }
            path.push(n.clone());
            let r = resolve_in(v, values, path)?;
            path.pop();
            r
        }
        Expr::Num(..) | Expr::Note(..) | Expr::Builtin(..) => e.clone(),
        Expr::Unit(x, u, s) => Expr::Unit(Box::new(resolve_in(x, values, path)?), *u, *s),
        Expr::Neg(x, s) => Expr::Neg(Box::new(resolve_in(x, values, path)?), *s),
        Expr::Bin(op, a, b, s) => Expr::Bin(
            *op,
            Box::new(resolve_in(a, values, path)?),
            Box::new(resolve_in(b, values, path)?),
            *s,
        ),
    })
}

// ---- Computing -----------------------------------------------------------

fn gcd(mut a: i128, mut b: i128) -> i128 {
    a = a.abs();
    b = b.abs();
    while b != 0 {
        let t = a % b;
        a = b;
        b = t;
    }
    a
}

/// `num / den` if it fits.
fn fraction(num: i128, den: i128) -> Option<Ratio> {
    if den == 0 {
        return None;
    }
    let g = gcd(num, den).max(1);
    let (mut n, mut d) = (num / g, den / g);
    if d < 0 {
        n = -n;
        d = -d;
    }
    Some(Ratio::new(i64::try_from(n).ok()?, i64::try_from(d).ok()?))
}

fn parts(r: Ratio) -> (i128, i128) {
    (r.num() as i128, r.den() as i128)
}

fn add(a: Ratio, b: Ratio) -> Option<Ratio> {
    let ((an, ad), (bn, bd)) = (parts(a), parts(b));
    fraction(
        an.checked_mul(bd)?.checked_add(bn.checked_mul(ad)?)?,
        ad.checked_mul(bd)?,
    )
}

fn mul(a: Ratio, b: Ratio) -> Option<Ratio> {
    let ((an, ad), (bn, bd)) = (parts(a), parts(b));
    fraction(an.checked_mul(bn)?, ad.checked_mul(bd)?)
}

fn div(a: Ratio, b: Ratio) -> Option<Ratio> {
    let ((an, ad), (bn, bd)) = (parts(a), parts(b));
    fraction(an.checked_mul(bd)?, ad.checked_mul(bn)?)
}

fn neg(a: Ratio) -> Ratio {
    Ratio::new(-a.num(), a.den())
}

/// The degree of a key as a MIDI note, `1` the tonic in octave 4, as the
/// music writes degrees.
pub fn degree_note(d: i64, key: Key) -> Option<i32> {
    if !(1..=21).contains(&d) {
        return None;
    }
    let scale: [i32; 7] = if key.minor {
        [0, 2, 3, 5, 7, 8, 10]
    } else {
        [0, 2, 4, 5, 7, 9, 11]
    };
    let step = (d - 1) as usize;
    Some(60 + key.tonic + scale[step % 7] + 12 * (step / 7) as i32)
}

fn whole(r: Ratio) -> Option<i64> {
    r.is_integer().then_some(r.num())
}

/// Computes an expression whose names have been resolved.
pub fn eval(e: &Expr, cx: &Ctx) -> Result<Val, Why> {
    let span = e.span();
    let big = || {
        Why::Fail(
            span,
            Message::TooBig {
                text: String::new(),
            },
        )
    };
    match e {
        Expr::Num(n, _) => Ok(Val::Num(*n)),
        Expr::Note(m, _) => Ok(Val::Note(*m)),
        Expr::Name(n, s) => fail(
            *s,
            Message::UnknownValue {
                name: n.clone(),
                closest: None,
            },
        ),
        Expr::Builtin(b, s) => {
            let v = match b {
                Builtin::Bar => cx.bar,
                Builtin::Loop => cx.round,
                Builtin::Beat => cx.beat,
                Builtin::Section => return fail(*s, Message::SectionNotYet),
            };
            v.map(|v| Val::Num(Ratio::int(v))).ok_or(Why::Needs(*b, *s))
        }
        Expr::Unit(x, u, _) => {
            let n = match eval(x, cx)? {
                Val::Num(n) => n,
                got => return fail(span, Message::UnitAfter { got }),
            };
            let thousand = Ratio::int(1000);
            Ok(match u {
                Unit::Time(t) => Val::Duration(n, *t),
                Unit::St => Val::Semitones(n),
                Unit::Degrees => Val::Degrees(n),
                Unit::Percent => Val::Percent(n),
                Unit::Hz => Val::Quantity(n, Measure::Hz),
                Unit::KHz => Val::Quantity(mul(n, thousand).ok_or_else(big)?, Measure::Hz),
                Unit::Ms => Val::Quantity(n, Measure::Ms),
                Unit::S => Val::Quantity(mul(n, thousand).ok_or_else(big)?, Measure::Ms),
                Unit::Db => Val::Quantity(n, Measure::Db),
            })
        }
        Expr::Neg(x, _) => Ok(match eval(x, cx)? {
            Val::Num(n) => Val::Num(neg(n)),
            Val::Semitones(n) => Val::Semitones(neg(n)),
            Val::Degrees(n) => Val::Degrees(neg(n)),
            Val::Duration(n, u) => Val::Duration(neg(n), u),
            Val::Quantity(n, m) => Val::Quantity(neg(n), m),
            Val::Percent(n) => Val::Percent(neg(n)),
            Val::Note(_) => return fail(span, Message::NoteNegative),
        }),
        Expr::Bin(op, a, b, _) => {
            let (x, y) = (eval(a, cx)?, eval(b, cx)?);
            binary(*op, x, y, span, cx.key)
        }
    }
}

fn binary(op: Op, x: Val, y: Val, span: Span, key: Key) -> Result<Val, Why> {
    use Val::*;
    let big = Why::Fail(
        span,
        Message::TooBig {
            text: String::new(),
        },
    );
    let mismatch = Why::Fail(
        span,
        Message::KindsMixed {
            op,
            left: x,
            right: y,
        },
    );
    // Moving a note: by degrees (a number, or `graus`) or by semitones.
    let move_note = |m: i32, n: Ratio, by_degrees: bool, down: bool| -> Result<Val, Why> {
        let Some(k) = whole(n) else {
            return fail(span, Message::NoteFraction);
        };
        // More than the keyboard can hold, by far.
        if k.abs() > 1000 {
            return Err(big.clone());
        }
        let k = if down { -k } else { k };
        let Ok(k) = i32::try_from(k) else {
            return Err(big.clone());
        };
        let to = if by_degrees {
            crate::motifs::by_degrees(m, key, k)
        } else {
            m.saturating_add(k)
        };
        Ok(Note(to))
    };
    match op {
        Op::Add | Op::Sub => {
            let down = op == Op::Sub;
            let sum = |a: Ratio, b: Ratio| {
                if down { add(a, neg(b)) } else { add(a, b) }
            };
            match (x, y) {
                (Num(a), Num(b)) => sum(a, b).map(Num).ok_or(big),
                (Note(m), Num(n) | Degrees(n)) => move_note(m, n, true, down),
                (Note(m), Semitones(n)) => move_note(m, n, false, down),
                (Num(n) | Degrees(n), Note(m)) if !down => move_note(m, n, true, false),
                (Semitones(n), Note(m)) if !down => move_note(m, n, false, false),
                (Note(_), Note(_)) if !down => fail(span, Message::NotesAdded),
                (Semitones(a), Semitones(b)) => sum(a, b).map(Semitones).ok_or(big),
                (Degrees(a), Degrees(b)) => sum(a, b).map(Degrees).ok_or(big),
                (Percent(a), Percent(b)) => sum(a, b).map(Percent).ok_or(big),
                (Duration(a, u), Duration(b, v)) if u == v => {
                    sum(a, b).map(|n| Duration(n, u)).ok_or(big)
                }
                (Quantity(a, u), Quantity(b, v)) if u == v => {
                    sum(a, b).map(|n| Quantity(n, u)).ok_or(big)
                }
                (Duration(..), Duration(..)) | (Quantity(..), Quantity(..)) => {
                    fail(span, Message::UnitsDiffer { left: x, right: y })
                }
                (
                    with
                    @ (Duration(..) | Quantity(..) | Percent(..) | Semitones(..) | Degrees(..)),
                    Num(_),
                )
                | (
                    Num(_),
                    with
                    @ (Duration(..) | Quantity(..) | Percent(..) | Semitones(..) | Degrees(..)),
                ) => fail(span, Message::MissingUnit { with }),
                _ => Err(mismatch),
            }
        }
        Op::Mul => {
            let scale = |v: Val, n: Ratio| -> Option<Val> {
                Some(match v {
                    Num(a) => Num(mul(a, n)?),
                    Semitones(a) => Semitones(mul(a, n)?),
                    Degrees(a) => Degrees(mul(a, n)?),
                    Duration(a, u) => Duration(mul(a, n)?, u),
                    Quantity(a, u) => Quantity(mul(a, n)?, u),
                    Percent(a) => Percent(mul(a, n)?),
                    Note(_) => return None,
                })
            };
            match (x, y) {
                (Note(_), _) | (_, Note(_)) => fail(span, Message::NoteTimes),
                (v, Num(n)) | (Num(n), v) => scale(v, n).ok_or(big),
                _ => Err(mismatch),
            }
        }
        Op::Div => match (x, y) {
            (_, Num(n)) if n.is_zero() => fail(span, Message::DivideByZero),
            (Note(_), _) | (_, Note(_)) => fail(span, Message::NoteTimes),
            (Num(a), Num(n)) => div(a, n).map(Num).ok_or(big),
            (Semitones(a), Num(n)) => div(a, n).map(Semitones).ok_or(big),
            (Degrees(a), Num(n)) => div(a, n).map(Degrees).ok_or(big),
            (Duration(a, u), Num(n)) => div(a, n).map(|v| Duration(v, u)).ok_or(big),
            (Quantity(a, u), Num(n)) => div(a, n).map(|v| Quantity(v, u)).ok_or(big),
            (Percent(a), Num(n)) => div(a, n).map(Percent).ok_or(big),
            _ => Err(mismatch),
        },
        Op::Mod => match (x, y) {
            (Num(a), Num(n)) => {
                let Some(n) = whole(n).filter(|n| *n > 0) else {
                    return fail(span, Message::BadMod);
                };
                // a - n·floor(a/n): from 0 to n - 1, also below zero.
                let q = Ratio::int(div(a, Ratio::int(n)).ok_or(big.clone())?.floor());
                add(a, neg(mul(q, Ratio::int(n)).ok_or(big.clone())?))
                    .map(Num)
                    .ok_or(big)
            }
            _ => Err(mismatch),
        },
    }
}

/// A value as a piece in `lang` writes it, for a message or `mostrar`:
/// `lá2`, `2 tempos`, `30%`.
pub fn say(v: Val, lang: crate::diag::Lang) -> String {
    use crate::diag::Lang;
    let n = |r: Ratio| {
        if r.is_integer() {
            r.num().to_string()
        } else {
            let f = r.to_f64();
            format!("{}", (f * 1e6).round() / 1e6)
        }
    };
    let word = |r: Ratio, one: &str, many: &str| {
        let w = crate::translate::spelling(
            if r == Ratio::int(1) || r == Ratio::int(-1) {
                one
            } else {
                many
            },
            lang,
        )
        .unwrap_or(many);
        format!("{} {w}", n(r))
    };
    match v {
        Val::Note(m) => {
            const EN: [&str; 12] = [
                "c", "c#", "d", "d#", "e", "f", "f#", "g", "g#", "a", "a#", "b",
            ];
            const PT: [&str; 12] = [
                "dó", "dó#", "ré", "ré#", "mi", "fá", "fá#", "sol", "sol#", "lá", "lá#", "si",
            ];
            const ES: [&str; 12] = [
                "do", "do#", "re", "re#", "mi", "fa", "fa#", "sol", "sol#", "la", "la#", "si",
            ];
            let names = match lang {
                Lang::En => EN,
                Lang::Pt => PT,
                Lang::Es => ES,
            };
            format!(
                "{}{}",
                names[m.rem_euclid(12) as usize],
                m.div_euclid(12) - 1
            )
        }
        Val::Degrees(r) => word(r, "degree", "degrees"),
        Val::Duration(r, u) => match u {
            TimeUnit::Bars => word(r, "bar", "bars"),
            TimeUnit::Beats => word(r, "beat", "beats"),
            TimeUnit::Eighths => word(r, "eighth", "eighths"),
            TimeUnit::Sixteenths => word(r, "sixteenth", "sixteenths"),
        },
        _ => show(v),
    }
}

/// A value as it is shown in a name: `virada(0.8)`, `subida(c4)`.
pub fn show(v: Val) -> String {
    let n = |r: Ratio| {
        if r.is_integer() {
            r.num().to_string()
        } else {
            let f = r.to_f64();
            format!("{}", (f * 1e6).round() / 1e6)
        }
    };
    match v {
        Val::Num(r) => n(r),
        Val::Note(m) => {
            const NAMES: [&str; 12] = [
                "c", "c#", "d", "d#", "e", "f", "f#", "g", "g#", "a", "a#", "b",
            ];
            format!(
                "{}{}",
                NAMES[m.rem_euclid(12) as usize],
                m.div_euclid(12) - 1
            )
        }
        Val::Semitones(r) => format!("{} st", n(r)),
        Val::Degrees(r) => format!("{} degrees", n(r)),
        Val::Duration(r, u) => format!(
            "{} {}",
            n(r),
            match u {
                TimeUnit::Bars => "bars",
                TimeUnit::Beats => "beats",
                TimeUnit::Eighths => "eighths",
                TimeUnit::Sixteenths => "sixteenths",
            }
        ),
        Val::Quantity(r, m) => format!("{} {}", n(r), m.unit()),
        Val::Percent(r) => format!("{}%", n(r)),
    }
}

/// A value written back as an expression, to bind it to a name.
pub fn as_expr(v: Val, span: Span) -> Expr {
    let unit = |r: Ratio, u: Unit| Expr::Unit(Box::new(Expr::Num(r, span)), u, span);
    match v {
        Val::Num(r) => Expr::Num(r, span),
        Val::Note(m) => Expr::Note(m, span),
        Val::Semitones(r) => unit(r, Unit::St),
        Val::Degrees(r) => unit(r, Unit::Degrees),
        Val::Duration(r, t) => unit(r, Unit::Time(t)),
        Val::Quantity(r, Measure::Hz) => unit(r, Unit::Hz),
        Val::Quantity(r, Measure::Ms) => unit(r, Unit::Ms),
        Val::Quantity(r, Measure::Db) => unit(r, Unit::Db),
        Val::Percent(r) => unit(r, Unit::Percent),
    }
}

/// The note a value plays in a bar: a note, or a number read as a degree
/// of the key, as `| 1 3 5 |` reads it.
pub fn as_note(v: Val, key: Key) -> Option<i32> {
    match v {
        Val::Note(m) => Some(m),
        Val::Num(n) => degree_note(whole(n)?, key),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lex::Cursor;

    const C: Key = Key {
        tonic: 0,
        minor: false,
    };

    fn read(src: &str) -> Expr {
        let mut c = Cursor::from_str(src, 0);
        let e = parse(&mut c).unwrap();
        assert!(c.at_end(), "{src}: left {:?}", c.rest().text);
        e
    }

    fn val(src: &str) -> Val {
        eval(&read(src), &Ctx::fixed(C)).unwrap()
    }

    #[test]
    fn numbers_are_exact() {
        assert_eq!(val("1/3 + 1/3 + 1/3"), Val::Num(Ratio::ONE));
        assert_eq!(val("0.1 + 0.2"), Val::Num(Ratio::new(3, 10)));
        assert_eq!(val("2 + 3 * 4"), Val::Num(Ratio::int(14)));
        assert_eq!(val("(2 + 3) * 4"), Val::Num(Ratio::int(20)));
        assert_eq!(val("-7 mod 4"), Val::Num(Ratio::int(1)));
        assert_eq!(val("10 - 2 - 3"), Val::Num(Ratio::int(5)));
    }

    #[test]
    fn notes_move_by_degrees_or_semitones() {
        assert_eq!(val("dó4 + 1"), Val::Note(62));
        assert_eq!(val("mi4 + 1"), Val::Note(65));
        assert_eq!(val("dó4 + 3 st"), Val::Note(63));
        assert_eq!(val("c4 - 1"), Val::Note(59));
        // F#3 keeps its sharp over the F below it: two degrees up is A#3.
        assert_eq!(val("fá#3 + 2 graus"), Val::Note(58));
    }

    #[test]
    fn units() {
        assert_eq!(
            val("1 colcheia * 3"),
            Val::Duration(Ratio::int(3), TimeUnit::Eighths)
        );
        assert_eq!(
            val("4 16ths"),
            Val::Duration(Ratio::int(4), TimeUnit::Sixteenths)
        );
        assert_eq!(
            val("300 Hz * 8"),
            Val::Quantity(Ratio::int(2400), Measure::Hz)
        );
        assert_eq!(val("4 kHz"), Val::Quantity(Ratio::int(4000), Measure::Hz));
        assert_eq!(val("50%"), Val::Percent(Ratio::int(50)));
    }

    #[test]
    fn mistakes_are_told() {
        let e = |src: &str| match eval(&read(src), &Ctx::fixed(C)) {
            Err(Why::Fail(_, m)) => m,
            other => panic!("{src}: {other:?}"),
        };
        assert_eq!(e("dó4 * 2"), Message::NoteTimes);
        assert_eq!(e("dó4 + mi4"), Message::NotesAdded);
        assert_eq!(e("dó4 + 1.5"), Message::NoteFraction);
        assert!(matches!(e("1 tempo + 2"), Message::MissingUnit { .. }));
        assert!(matches!(e("300 Hz + 20 ms"), Message::UnitsDiffer { .. }));
        assert_eq!(e("3 / 0"), Message::DivideByZero);
        assert_eq!(e("3 mod 0"), Message::BadMod);
        assert_eq!(e("seção"), Message::SectionNotYet);
        let mut c = Cursor::from_str("lá", 0);
        assert!(matches!(
            parse(&mut c),
            Err((_, Message::NoteWithoutOctave { .. }))
        ));
    }

    #[test]
    fn built_ins_wait_for_their_bar() {
        let e = read("compasso mod 4 + 1");
        assert!(matches!(
            eval(&e, &Ctx::fixed(C)),
            Err(Why::Needs(Builtin::Bar, _))
        ));
        let at = |bar| {
            eval(
                &e,
                &Ctx {
                    bar: Some(bar),
                    ..Ctx::fixed(C)
                },
            )
            .unwrap()
        };
        assert_eq!(at(1), Val::Num(Ratio::int(2)));
        assert_eq!(at(4), Val::Num(Ratio::int(1)));
        assert_eq!(read("volta").builtin().unwrap().0, Builtin::Loop);
        assert_eq!(read("tiempo").builtin().unwrap().0, Builtin::Beat);
    }

    #[test]
    fn names_resolve_and_circles_are_told() {
        let mut values = HashMap::new();
        values.insert("um".to_string(), read("dois + 1"));
        values.insert("dois".to_string(), read("2"));
        assert_eq!(
            eval(&resolve(&read("um * 2"), &values).unwrap(), &Ctx::fixed(C)).unwrap(),
            Val::Num(Ratio::int(6))
        );
        values.insert("dois".to_string(), read("um"));
        assert!(matches!(
            resolve(&read("um"), &values),
            Err((_, Message::ValueCycle { .. }))
        ));
        assert!(matches!(
            resolve(&read("raix"), &values),
            Err((_, Message::UnknownValue { .. }))
        ));
    }

    #[test]
    fn anything_typed_ends_quickly() {
        let deep = format!("{}1{}", "(".repeat(10_000), ")".repeat(10_000));
        let long = vec!["1"; 10_000].join(" + ");
        let minus = format!("{}1", "-".repeat(10_000));
        for src in [deep, long, minus] {
            let mut c = Cursor::from_str(&src, 0);
            assert!(matches!(parse(&mut c), Err((_, Message::TooBig { .. }))));
        }
        let mut values = HashMap::new();
        for i in 0..100 {
            values.insert(format!("v{i}"), read(&format!("v{} + 1", i + 1)));
        }
        values.insert("v100".to_string(), read("1"));
        assert!(matches!(
            resolve(&read("v0"), &values),
            Err((_, Message::TooBig { .. }))
        ));
        assert!(matches!(
            eval(&read("dó4 + 99999999"), &Ctx::fixed(C)),
            Err(Why::Fail(_, Message::TooBig { .. }))
        ));
    }

    #[test]
    fn an_expression_stops_where_a_motion_goes_on() {
        let mut c = Cursor::from_str("300 Hz -> 4000 Hz over 4 bars", 0);
        let e = parse(&mut c).unwrap();
        assert_eq!(e.literal().unwrap().0, Ratio::int(300));
        assert!(c.eat("->"));
    }
}
