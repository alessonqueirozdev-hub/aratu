// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Alesson Lucas Oliveira de Queiroz. Terms: LICENSE and NOTICE.md.
//! The piece as written: statements in order, and music lines as bars,
//! beats and the parts that share each beat.

use crate::span::Span;
use crate::theory::{Chord, Dyn, Key, Meter};

/// A whole piece: every statement in the order written.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Ast {
    pub stmts: Vec<Stmt>,
    /// The piece's melody lists, by name, with how many melodies each has.
    pub lists: Vec<(String, usize)>,
    /// The piece's twelve-tone rows (and other note vectors), by name.
    pub rows: Vec<(String, Vec<i32>)>,
    /// The numbers written as values (`seja forca = 0.8`), for their knobs.
    pub values: Vec<ValueKnob>,
    /// Every keyword read, where it is written and which (`said` names
    /// what a place reads it as: `to@range` is the `to` of a range of
    /// bars), sorted: what shows the piece in another language.
    pub said: Vec<(Span, String)>,
}

/// A number written as a value, which the editor draws as a knob.
#[derive(Clone, Debug, PartialEq)]
pub struct ValueKnob {
    pub name: String,
    /// Where the number is written.
    pub span: Span,
    pub value: f64,
}

/// Where a statement was written.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Scope {
    Top,
    Pattern(String),
    Section(String),
}

/// When a statement takes effect.
#[derive(Clone, Debug, PartialEq)]
pub enum When {
    /// Written without a time: from the start, or, while playing live, from
    /// the bar line after it was written.
    Bare,
    /// `at bar 30:`
    AtBar(i64, Span),
    /// `at bar 9 beat 3:`, or `beat 2.5` between the beats.
    AtBeat { bar: i64, beat: f64, span: Span },
    /// `from bar 9 to 16:`: for those bars, then back to what was before.
    Range { from: i64, to: i64, span: Span },
    /// `every 4 bars:` (the last bar of each group) or `every 8 bars, first:`.
    Every {
        bars: i64,
        first: bool,
        span: Span,
        /// `every 2 beats:`: the count is in beats (a moving parameter
        /// started again that often).
        beats: bool,
    },
    /// `now:` at the next beat when playing live.
    Now,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Stmt {
    pub scope: Scope,
    /// The part block the statement is in, such as `drums` in `drums { ... }`.
    pub part: Option<Name>,
    pub when: When,
    pub kind: StmtKind,
    pub span: Span,
    /// `se volta == 4: …`: the bars it holds in (phase 3).
    pub cond: Option<crate::cond::Cond>,
}

/// A name with where it is written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Name {
    pub text: String,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq)]
pub enum StmtKind {
    // The frame of the piece.
    Meter(Meter),
    Tempo(f64),
    Key(Key),
    /// `tuning: werckmeister iii`, `tuning: 19-edo, A = 432`.
    Tuning(crate::tuning::Tuning),
    /// `pickup: beat 4`: the piece starts on that beat of an incomplete bar.
    Pickup(i64),
    Seed(Seed),
    /// `form: intro verse x2 chorus`; with `once` (`uma vez`, `una vez`)
    /// at its end, the form plays through once and the piece ends.
    Form(Vec<FormEntry>, bool),

    /// `hh = cc cc co cc`
    Line(LineDef),
    /// `bass.reverb.mix = 0.42`, or `reverb.mix = 0.42` inside `bass { }`;
    /// `lowpass.cutoff = 400 Hz -> 4000 Hz over 4 bars` moves it.
    Param {
        path: Vec<Name>,
        value: Value,
        sweep: Option<Sweep>,
    },
    /// `bass: synth.saw -> lowpass -> reverb`
    Chain {
        target: Option<Name>,
        units: Vec<Name>,
    },
    /// `piano: mf`
    Level {
        target: Name,
        dynamic: Dyn,
    },
    /// `guitar: out` (silent from then on) or `guitar: in` (back).
    Mute {
        target: Name,
        muted: bool,
    },
    /// `piano: cresc to ff over 4 bars`, `all: fade out over 8 bars`
    LevelRamp {
        target: Name,
        to: LevelTarget,
        length: Length,
    },
    /// `swing 60%`, `piano: rubato 10%`, `humanize 5 ms`
    Feel {
        target: Option<Name>,
        feel: Feel,
    },

    /// `play groove x3, fill`; with `once`, played through once and then
    /// the pattern that was playing goes on where it would be.
    Play {
        entries: Vec<PlayEntry>,
        once: bool,
    },
    /// `add crash`: a pattern played on top of the current one; with
    /// `once`, only for its own length.
    Add {
        pattern: Name,
        once: bool,
    },

    /// `tempo 130`, `rit to 80 over 2 bars`, `a tempo`, `tempo primo`
    TempoChange(TempoChange),
    /// `meter 7/8` after `at bar 17:`
    MeterChange(Meter),
    /// `key D major` after `at bar 17:`
    KeyChange(Key),

    /// `hh.rotate 1`, `bass.transpose +12`
    Transform {
        target: Name,
        transform: Transform,
    },

    // Gestures for the stage.
    /// `breakdown`: the drums, the percussion and the bass go out.
    Breakdown,
    /// `drop`: everything comes back, on a crash.
    Drop,
    /// `build over 8 bars`: a snare roll that doubles its speed as it
    /// grows louder, and a highpass rising on every part, up to its end.
    Build(Length),
    /// `solo bass`: only that part plays; `solo off` ends it.
    Solo(Option<Name>),
    /// `groove house`: the lines of a ready-made beat.
    Groove(Name),
    /// `bass.wave`, `arp.roll`: a drawing of what a part or a line plays,
    /// under the line where it is written.
    Show {
        target: Name,
        visual: Visual,
    },
    /// `mostrar passo`, `mostrar compasso`, `mostrar`: what a value is,
    /// written in the editor's console as the piece plays; it changes no
    /// sound. `lang` is the language `mostrar` is written in, which the
    /// console writes in.
    Print {
        what: Printed,
        lang: crate::diag::Lang,
    },
    /// `pad: duck by kick 70% over 1 beat`: the part's volume dips at each
    /// hit of another part or line and comes back over the length.
    Duck {
        target: Name,
        source: Name,
        /// How much of the volume goes at the hit, from 0 to 1.
        amount: f64,
        /// How long it takes to come back.
        length: Length,
    },
}

/// What `mostrar` shows.
#[derive(Clone, Debug, PartialEq)]
pub enum Printed {
    /// `mostrar` alone: the bar, and the section when the piece has a form.
    All,
    /// `mostrar seção`: the section playing.
    Section,
    /// `mostrar passo * 2`: a value, with the expression as written.
    Value {
        expr: crate::expr::Expr,
        label: String,
    },
}

/// What `bass.wave` and `arp.roll` draw under their line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Visual {
    /// The sound's wave, as an oscilloscope draws it.
    Wave,
    /// The notes of the bar as they pass, a row for each pitch or drum,
    /// like a piano roll.
    Roll,
}

impl Visual {
    pub fn name(self) -> &'static str {
        match self {
            Visual::Wave => "wave",
            Visual::Roll => "roll",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Seed {
    Fixed(u64),
    Random,
}

#[derive(Clone, Debug, PartialEq)]
pub struct FormEntry {
    pub section: Name,
    pub times: u32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PlayEntry {
    pub pattern: Name,
    pub times: u32,
}

/// A number with an optional unit, `800 Hz`, `0.42`, `10%`.
#[derive(Clone, Debug, PartialEq)]
pub struct Value {
    pub number: f64,
    pub unit: Option<String>,
    /// Where the number itself is written, for the knob that rewrites it;
    /// empty for a number computed from values, which has no knob of its own.
    pub number_span: Span,
    pub span: Span,
    /// A number that changes as the piece plays (`200 Hz * (compasso mod 4
    /// + 1)`), computed again at each bar line; `number` is its first.
    pub each: Option<Box<crate::expr::Expr>>,
}

/// What may follow a parameter's value: `-> 4000 Hz over 4 bars`, or
/// `<->` to go there and back again and again, with `back over 2 beats`
/// for another length back and `loop` to start again at the end.
#[derive(Clone, Debug, PartialEq)]
pub struct Sweep {
    pub to: Value,
    pub rise: Length,
    /// How long the way back to the first value takes, when it goes back.
    pub fall: Option<Length>,
    /// Starts again when it ends.
    pub repeat: bool,
}

/// `4 bars`, `2 beats`, `3 eighths`, `1.5 sixteenths`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Length {
    pub count: f64,
    pub unit: TimeUnit,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TimeUnit {
    Bars,
    Beats,
    Eighths,
    Sixteenths,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum LevelTarget {
    Dynamic(Dyn),
    /// `fade out`
    Silence,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Feel {
    /// Delay of the second eighth, 50% straight, 66% triplet feel.
    Swing(f64),
    /// How much time is robbed and given back, in percent of a beat.
    Rubato(f64),
    /// Random deviation in milliseconds.
    Humanize(f64),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TempoChange {
    Set(f64),
    /// `rit`/`rall`/`accel to N over 2 bars`, or `tempo A -> N over 8 beats`.
    Ramp {
        from: Option<f64>,
        to: f64,
        length: Length,
    },
    ATempo,
    Primo,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Transform {
    Rotate(i64),
    Density(f64),
    Velocity(f64),
    Transpose(i64),
    /// `melodia.transpose +2 graus`: by degrees of the key.
    Degrees(i64),
    Invert,
    Retrograde,
    /// `bass.ri`: inverted and backwards.
    RetroInvert,
    Augment,
    Diminish,
    /// `hh.fast 2`: that many bars of the line in each bar.
    Fast(u32),
    /// `bass.slow 2`: each bar of the line over that many bars.
    Slow(u32),
    /// `lead.echo 1 eighth x3`: each sound again that much later, softer,
    /// that many times.
    Echo {
        length: Length,
        times: u32,
    },
}

/// How the symbols of a line are read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineKind {
    /// Notes with octaves: `c4 e g`.
    Pitched,
    /// Drum symbols: `cc cc co cc`.
    Drums,
    /// A lead sheet: `| Am | F | C G |`.
    Chords,
    /// A strum pattern: `D du -u du`.
    Strum,
    /// A percussion instrument with strokes of its own: `pandeiro = pd td`.
    Percussion(Perc),
    /// An arpeggiator on the part's chords: `arp = up 16ths`.
    Arp,
}

/// The way an arpeggiator goes through the chord's notes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArpWay {
    Up,
    Down,
    /// Up, then down, without playing the top and the bottom twice.
    UpDown,
    /// One of the chord's notes, chosen each step.
    Random,
}

/// `arp = up 16ths 2 octaves`: the steps of an arpeggiator.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ArpStyle {
    pub way: ArpWay,
    pub step: ArpStep,
    /// Over how many octaves the chord's notes are spread.
    pub octaves: u8,
}

/// How long an arpeggiator's step is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArpStep {
    /// A note value: 8 for eighths, 16 for sixteenths, so a beat of 6/8
    /// has three eighths and one of 4/4 two.
    Note(u32),
    /// So many steps a beat, whatever the meter: 1 for `beats`, 3 for
    /// `triplets`.
    PerBeat(u32),
}

/// Brazilian percussion, and the flamenco cajón (see [`crate::percussion`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Perc {
    Pandeiro,
    Zabumba,
    Triangle,
    Agogo,
    Surdo,
    Tamborim,
    Alfaia,
    Gongue,
    Shaker,
    Cuica,
    Cajon,
}

#[derive(Clone, Debug, PartialEq)]
pub struct LineDef {
    pub name: Name,
    pub kind: LineKind,
    pub bars: Vec<Bar>,
    /// Where the music after `=` is written.
    pub music_span: Span,
    /// `temas.random`: the melodies of a list, one chosen each time round;
    /// how many bars each has, in order. Empty for any other line.
    pub variants: Vec<usize>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Bar {
    pub span: Span,
    pub content: BarContent,
    /// `|:` before the bar.
    pub repeat_start: bool,
    /// `|1`, `|2` before the bar: it starts that ending.
    pub ending: Option<u32>,
    /// `:|` after the bar, with how many times the passage is played.
    pub repeat_end: Option<u32>,
    pub markers: Vec<(Marker, Span)>,
    pub jump: Option<(Jump, Span)>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum BarContent {
    Beats(Vec<Beat>),
    /// `%` (1) or `%%` (2): repeat the previous bar or two.
    Simile(u8),
    /// `| - |`: a whole bar of rest in any meter; `| - x8 |`: eight bars.
    Rest(u32),
}

/// What sounds in one beat (or, in a chord line, one equal share of the bar).
#[derive(Clone, Debug, PartialEq)]
pub struct Beat {
    pub slots: Vec<Slot>,
    pub span: Span,
    /// How many beats it takes: 1, or more for a tuplet across beats
    /// (`2[c d e]`, three notes in two beats) or a group of an additive
    /// meter (`7/8 = 2+2+3`, written `cc cc ccc`).
    pub len: u32,
    /// A Euclidean rhythm alone in its bar, `| b(3,8) |`: it spreads over
    /// the whole bar, as a rest alone does, whatever the meter.
    pub fill: bool,
}

/// One equal part of a beat or of a group.
#[derive(Clone, Debug, PartialEq)]
pub enum Slot {
    Hit(Hit),
    /// `_`: the sound before lasts one more part.
    Hold(Span),
    /// `-`
    Rest(Span),
    /// `[d e]`: the parts inside share this one.
    Group(Vec<Slot>, Span),
    /// `{a|b}`: one of these, chosen each time round.
    Choice(Vec<Vec<Slot>>, Span),
    /// `| se par(volta): riff senão: riff.inv |`: one of two, chosen by a
    /// condition where it sounds (phase 3).
    If(Box<IfSlot>, Span),
}

/// The two ways of a beat written under a condition in a bar.
#[derive(Clone, Debug, PartialEq)]
pub struct IfSlot {
    pub cond: crate::cond::Cond,
    pub then: Vec<Slot>,
    pub otherwise: Vec<Slot>,
}

impl Slot {
    pub fn span(&self) -> Span {
        match self {
            Slot::Hit(h) => h.span,
            Slot::Hold(s)
            | Slot::Rest(s)
            | Slot::Group(_, s)
            | Slot::Choice(_, s)
            | Slot::If(_, s) => *s,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Hit {
    pub span: Span,
    pub sound: Sound,
    pub accent: bool,
    /// `s!`: marcato, stronger than an accent.
    pub marcato: bool,
    /// `(s)`: a ghost note, barely touched.
    pub ghost: bool,
    pub staccato: bool,
    pub fermata: bool,
    /// How many times as long a fermata holds: 2, or `^3` for three.
    pub hold: u8,
    /// `~`: a roll, fast strokes filling the hit's length (a tremolo on a
    /// note).
    pub roll: bool,
    /// `Am:arp`, `c4+e4+g4:arp`: the notes rolled from the lowest up.
    pub arp: bool,
    /// `c5:tr`, `c5:mord`: a trill or a mordent on the note.
    pub ornament: Option<Ornament>,
    /// Grace notes, played just before it in no time of their own: `` `d5 ``
    /// written before a note, or `` `s `` (a flam) and ``` ``s ``` (a drag)
    /// on a drum, its own stroke.
    pub grace: Vec<Sound>,
    /// `?` (0.5) or `?30%` (0.3): the chance the hit is played.
    pub chance: Option<f64>,
    pub hairpin: Option<Hairpin>,
    /// `p:` written before it.
    pub dynamic: Option<Dyn>,
}

impl Hit {
    /// A sound with no marks.
    pub fn new(sound: Sound, span: Span) -> Hit {
        Hit {
            span,
            sound,
            accent: false,
            marcato: false,
            ghost: false,
            staccato: false,
            fermata: false,
            hold: 2,
            roll: false,
            arp: false,
            ornament: None,
            grace: Vec::new(),
            chance: None,
            hairpin: None,
            dynamic: None,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Sound {
    /// One or more notes sounding together, as MIDI note numbers.
    Notes(Vec<i32>),
    Drum(char),
    Strum(Stroke),
    Chord(Chord),
    /// A step of an arpeggiator: which note of the chord sounding it plays
    /// is found where it falls.
    Arp(ArpStyle),
    /// A note computed from values as the piece plays: `raiz+volta`.
    Value(Box<BarValue>),
}

/// A note that reads the bar, the round or the beat, kept to be computed
/// where it sounds.
#[derive(Clone, Debug, PartialEq)]
pub struct BarValue {
    pub expr: crate::expr::Expr,
    /// The key its degrees count in: the piece's first, as motifs use.
    pub key: crate::theory::Key,
    /// Empty when the expression is the note; otherwise the notes it moves
    /// (`riff+volta`): the expression is then the move, in degrees or `st`.
    pub base: Vec<i32>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stroke {
    Down,
    Up,
    Muted,
    /// A tap on the guitar's top, the flamenco *golpe*: no strings.
    Tap,
    /// A down strum and a golpe together, as flamenco plays its accents.
    DownTap,
}

/// A note decorated with its neighbour in the key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ornament {
    /// `:tr`: the note and the one above, in turn, for its whole length;
    /// `:tr#` and `:trb` raise or lower the one above, as the sharp or flat
    /// over a score's `tr`.
    Trill { alter: i32 },
    /// `:mord`: the note, the one above and the note again, quickly, at its
    /// start; `:mordi`, the one below.
    Mordent { lower: bool },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hairpin {
    Crescendo,
    Diminuendo,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Marker {
    Segno,
    Fine,
    Coda,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Jump {
    /// `D.C.` (to the start) or `D.S.` (to the segno), with where to stop.
    Back { to_segno: bool, al: Al },
    /// `to coda`
    ToCoda,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Al {
    /// Play on to the end.
    End,
    Fine,
    Coda,
}

impl Jump {
    pub fn words(self) -> &'static str {
        match self {
            Jump::Back {
                to_segno: false,
                al: Al::End,
            } => "D.C.",
            Jump::Back {
                to_segno: false,
                al: Al::Fine,
            } => "D.C. al fine",
            Jump::Back {
                to_segno: false,
                al: Al::Coda,
            } => "D.C. al coda",
            Jump::Back {
                to_segno: true,
                al: Al::End,
            } => "D.S.",
            Jump::Back {
                to_segno: true,
                al: Al::Fine,
            } => "D.S. al fine",
            Jump::Back {
                to_segno: true,
                al: Al::Coda,
            } => "D.S. al coda",
            Jump::ToCoda => "to coda",
        }
    }
}
