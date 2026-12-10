// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Alesson Lucas Oliveira de Queiroz. Terms: LICENSE and NOTICE.md.
//! Counted loops (phase 2): `para i de 1 a 4`, `for i in 1 to 4`,
//! `para cada x em [dó4 mi4 sol4]`, `for each x in [c4 e4 g4]`.
//!
//! A loop is unrolled when the text is read, as `x4` is: its bounds are
//! fixed (numbers, sums, values; never a built-in), and it has a bound on
//! its rounds, so reading a piece always ends.

use crate::diag::Message;
use crate::expr::{Expr, Fail, Val};
use crate::lex::Cursor;
use crate::motifs::Library;
use crate::ratio::Ratio;
use crate::span::Span;

/// The most rounds of one loop in a bar.
pub const MAX_IN_BAR: usize = 64;
/// The most rounds of one loop of statements.
pub const MAX_ROUNDS: usize = 256;
/// The most rounds of all the loops of a piece's statements together.
pub const MAX_TOTAL: usize = 1024;

/// A loop's name and the values it takes, in order.
#[derive(Clone, Debug)]
pub struct Header {
    pub name: String,
    pub span: Span,
    pub values: Vec<(Val, Span)>,
}

/// Reads a loop's header, after `para`/`for`, up to its `:` or the end: a
/// count (`i de 1 a 4`, `i in 1 to 4`) or a list (`cada x em [ … ]`).
pub fn header(c: &mut Cursor, lib: &Library, most: usize) -> Result<Header, Fail> {
    let start = c.offset();
    let shape = |c: &mut Cursor| {
        let at = c.offset();
        let r = c.clone().rest();
        (
            if r.text.is_empty() {
                Span::new(start, at.max(start + 1))
            } else {
                r.span
            },
            Message::LoopShape,
        )
    };
    let each = c.keyword("each");
    let Some((name, ns)) = c.name() else {
        return Err(shape(c));
    };
    crate::level::saw(Span::new(start, ns.end), crate::level::Feature::Loop);
    if each {
        // `em`, `en`, `in`
        let member = match c.name() {
            Some((w, s)) if crate::words::MEMBER.contains(&crate::words::fold(w).as_str()) => {
                c.heard(s, "member");
                true
            }
            _ => false,
        };
        if !member || !c.eat("[") {
            return Err(shape(c));
        }
        let mut values = Vec::new();
        loop {
            if c.eat("]") {
                break;
            }
            c.eat(",");
            if c.eat("]") {
                break;
            }
            let e = crate::expr::parse(c)?;
            values.push(fixed(&e, lib, c)?);
            if values.len() > most {
                return Err((ns, Message::LoopTooLong { most }));
            }
            if c.at_end() {
                return Err(shape(c));
            }
        }
        return Ok(Header {
            name: name.to_string(),
            span: ns,
            values,
        });
    }
    // `de`, `from`, or `in` (`for i in 1 to 4`): the count's word.
    let opens = if c.keyword("from") {
        c.rename_last("from@loop", None, None);
        true
    } else {
        match c.clone().name() {
            Some((w, s)) if crate::words::MEMBER.contains(&crate::words::fold(w).as_str()) => {
                c.name();
                c.heard(s, "from@loop");
                true
            }
            _ => false,
        }
    };
    if !opens {
        return Err(shape(c));
    }
    let first = crate::expr::parse_plain(c)?;
    let (a, as_) = whole(&first, lib, c)?;
    if !c.keyword("to") {
        return Err(shape(c));
    }
    c.rename_last("to@loop", None, None);
    let last = crate::expr::parse_plain(c)?;
    let (b, bs) = whole(&last, lib, c)?;
    let count = (b - a).unsigned_abs() as usize + 1;
    if count > most {
        return Err((as_.join(bs), Message::LoopTooLong { most }));
    }
    let step = if b >= a { 1 } else { -1 };
    let values = (0..count as i64)
        .map(|k| (Val::Num(Ratio::int(a + step * k)), as_.join(bs)))
        .collect();
    Ok(Header {
        name: name.to_string(),
        span: ns,
        values,
    })
}

fn fixed(e: &Expr, lib: &Library, c: &Cursor) -> Result<(Val, Span), Fail> {
    let e = lib.resolve(e)?;
    match crate::expr::eval(&e, &crate::expr::Ctx::fixed(lib.key_or_c())) {
        Ok(v) => Ok((v, e.span())),
        Err(crate::expr::Why::Fail(s, m)) => Err((s, m)),
        Err(crate::expr::Why::Needs(_, s)) => Err((
            s,
            Message::FixedNeeded {
                builtin: c.text_of(s).to_string(),
            },
        )),
    }
}

fn whole(e: &Expr, lib: &Library, c: &Cursor) -> Result<(i64, Span), Fail> {
    match fixed(e, lib, c)? {
        (Val::Num(n), s) if n.is_integer() && n.num().abs() <= 1_000_000 => Ok((n.num(), s)),
        (got, s) => Err((
            s,
            Message::WrongKind {
                want: crate::diag::Wanted::WholeNumber,
                got: Some(got),
            },
        )),
    }
}

/// Whether a loop's name may be one: the rules of a value's name.
pub fn good_name(name: &str, lib: &Library) -> bool {
    !(crate::parse::spelt_like_a_note(name)
        || crate::theory::Dyn::parse(name).is_some()
        || crate::words::is_any_keyword(name)
        || lib.sees(name)
        || lib.motifs.contains_key(name))
}
