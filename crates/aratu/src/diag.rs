// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Alesson Lucas Oliveira de Queiroz. Terms: LICENSE and NOTICE.md.
//! Diagnostics in a musician's words, in Portuguese, Spanish and English.
//!
//! A diagnostic carries what went wrong as data ([`Message`]); the words are
//! produced on demand in the reader's language, so the editor can switch
//! language without compiling again and tests can match on the data.

use crate::ratio::Ratio;
use crate::span::Span;

/// The language messages are written in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Lang {
    #[default]
    Pt,
    En,
    Es,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Severity {
    /// The piece cannot be played as written.
    Error,
    /// The piece plays, but probably not as meant.
    Warning,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Diagnostic {
    pub severity: Severity,
    pub span: Span,
    pub message: Message,
}

impl Diagnostic {
    pub fn error(span: Span, message: Message) -> Diagnostic {
        Diagnostic {
            severity: Severity::Error,
            span,
            message,
        }
    }

    pub fn warning(span: Span, message: Message) -> Diagnostic {
        Diagnostic {
            severity: Severity::Warning,
            span,
            message,
        }
    }

    pub fn text(&self, lang: Lang) -> String {
        self.message.text(lang)
    }

    pub fn is_error(&self) -> bool {
        self.severity == Severity::Error
    }
}

/// What a name was given to, for a message about the name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Defined {
    Motif,
    Row,
    List,
}

/// What a statement expected to find, named for the message.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Thing {
    Number,
    Meter,
    Key,
    Name,
    BarNumber,
    Dynamic,
    Colon,
    Bars,
    Beat,
    Value,
    /// How long a parameter takes to move: `over 4 bars`.
    Length,
    /// The word `bars` after `every 4`.
    BarsWord,
    /// `to 16` after `from bar 9`.
    RangeEnd,
    /// An arpeggiator's steps: `16ths`, `8ths`, `triplets`.
    ArpStep,
    /// What a part ducks under: `duck by kick`.
    DuckSource,
}

impl Thing {
    fn words(self, lang: Lang) -> &'static str {
        use Lang::*;
        use Thing::*;
        match (self, lang) {
            (Number, En) => "a number",
            (Number, Pt) => "um número",
            (Meter, En) => "a meter such as 4/4",
            (Meter, Pt) => "uma fórmula de compasso como 4/4",
            (Key, En) => "a key such as A minor",
            (Key, Pt) => "um tom como A minor",
            (Name, En) => "a name",
            (Name, Pt) => "um nome",
            (BarNumber, En) => "a bar number",
            (BarNumber, Pt) => "um número de compasso",
            (Dynamic, En) => "a dynamic mark (ppp pp p mp mf f ff fff)",
            (Dynamic, Pt) => "uma dinâmica (ppp pp p mp mf f ff fff)",
            (Colon, En) => "a colon",
            (Colon, Pt) => "dois-pontos",
            (Bars, En) => "a length such as `over 4 bars`",
            (Bars, Pt) => "uma duração como `over 4 bars`",
            (Beat, En) => "a beat such as `beat 4`",
            (Beat, Pt) => "um tempo como `beat 4`",
            (Value, En) => "a value",
            (Value, Pt) => "um valor",
            (BarsWord, En) => "`bars` (every counts whole bars)",
            (BarsWord, Pt) => "`bars` (o every conta compassos inteiros)",
            (BarsWord, Es) => "`bars` (every cuenta compases enteros)",
            (RangeEnd, En) => "`to` and the last bar, such as `to 16`",
            (RangeEnd, Pt) => "`to` e o último compasso, como `to 16`",
            (RangeEnd, Es) => "`to` y el último compás, como `to 16`",
            (Length, En) => {
                "a length such as `over 4 bars`, `over 2 beats`, `over 8 eighths` or `over 16 sixteenths`"
            }
            (Length, Pt) => {
                "uma duração como `over 4 bars` (compassos), `over 2 beats` (tempos), `over 8 eighths` (colcheias) ou `over 16 sixteenths` (semicolcheias)"
            }
            (Number, Es) => "un número",
            (Meter, Es) => "una indicación de compás como 4/4",
            (Key, Es) => "una tonalidad como A minor",
            (Name, Es) => "un nombre",
            (BarNumber, Es) => "un número de compás",
            (Dynamic, Es) => "una dinámica (ppp pp p mp mf f ff fff)",
            (Colon, Es) => "dos puntos",
            (Bars, Es) => "una duración como `over 4 bars`",
            (Beat, Es) => "un tiempo como `beat 4`",
            (Value, Es) => "un valor",
            (Length, Es) => {
                "una duración como `over 4 bars` (compases), `over 2 beats` (tiempos), `over 8 eighths` (corcheas) o `over 16 sixteenths` (semicorcheas)"
            }
            (ArpStep, En) => {
                "the steps, such as `16ths`, `8ths`, `triplets` or `beats`, and maybe `2 octaves`"
            }
            (ArpStep, Pt) => {
                "os passos, como `16ths` (semicolcheias), `8ths` (colcheias), `triplets` (tercinas) ou `beats` (tempos), e talvez `2 octaves` (oitavas)"
            }
            (ArpStep, Es) => {
                "los pasos, como `16ths` (semicorcheas), `8ths` (corcheas), `triplets` (tresillos) o `beats` (tiempos), y quizá `2 octaves` (octavas)"
            }
            (DuckSource, En) => {
                "`by` and the part or line it makes room for, such as `duck by kick`"
            }
            (DuckSource, Pt) => {
                "`by` (com) e a parte ou linha para a qual ela abre espaço, como `duck by kick`"
            }
            (DuckSource, Es) => {
                "`by` (con) y la parte o línea a la que le hace sitio, como `duck by kick`"
            }
        }
    }
}

/// A kind of change in the frame of the piece.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Change {
    Tempo,
    Meter,
    Key,
}

impl Change {
    fn words(self, lang: Lang) -> &'static str {
        match (self, lang) {
            (Change::Tempo, Lang::En) => "tempo",
            (Change::Tempo, Lang::Pt) => "andamento",
            (Change::Meter, Lang::En) => "meter",
            (Change::Meter, Lang::Pt) => "fórmula de compasso",
            (Change::Key, Lang::En) => "key",
            (Change::Key, Lang::Pt) => "tom",
            (Change::Tempo, Lang::Es) => "tempo",
            (Change::Meter, Lang::Es) => "indicación de compás",
            (Change::Key, Lang::Es) => "tonalidad",
        }
    }
}

/// Everything Aratu can say about a piece.
#[derive(Clone, Debug, PartialEq)]
pub enum Message {
    // Layout of blocks.
    UnclosedBlock {
        name: String,
    },
    StrayClose,

    // Statements.
    UnknownLine,
    Expected {
        what: Thing,
        after: String,
    },
    Unexpected {
        text: String,
    },
    BadMeter {
        text: String,
    },
    TempoOutOfRange {
        bpm: f64,
    },
    UnknownKey {
        text: String,
    },
    UnknownTuning {
        text: String,
    },
    DuplicateHeader {
        name: String,
    },
    BadPickup {
        beat: i64,
        beats: i64,
    },
    BarZero,
    /// `volume =` or `bass.reverb.mix =` with no number after `=`.
    MissingNumber {
        /// What is written before `=`.
        name: String,
        /// A number that fits, with its unit: `0.8`, `2000 Hz`.
        example: Option<String>,
        /// No part is named, so the number would hold for every part.
        every_part: bool,
    },
    /// `bass =` with no music after `=`.
    EmptyLine {
        name: String,
    },
    /// `motif riff =` or `row serie =` with nothing after `=`.
    EmptyDefinition {
        name: String,
        row: bool,
    },

    // Music lines.
    UnclosedBracket {
        open: char,
    },
    UnexpectedChar {
        ch: char,
    },
    UnknownNote {
        text: String,
    },
    GluedNotes {
        first: String,
        second: String,
    },
    /// Two notes glued inside brackets: only a space is missing.
    GluedNotesInGroup {
        first: String,
        second: String,
    },
    UnknownDrum {
        ch: char,
    },
    UnknownStrum {
        ch: char,
    },
    UnknownChord {
        text: String,
    },
    UnknownMark {
        word: String,
    },
    ChanceRange {
        percent: f64,
    },
    DynamicBeforeNothing,
    /// `c5:trem`: a word after a note that is no technique.
    UnknownTechnique {
        word: String,
        closest: Option<String>,
    },
    /// `s:tr`: a trill or a mordent on what has no note above or below.
    OrnamentNeedsNote {
        word: String,
    },
    /// `` `d5 `` with no note after it to lead into.
    GraceBeforeNothing,
    EmptyBrackets,
    EmptyChoice,
    MisplacedMarker {
        marker: String,
    },
    MisplacedJump {
        jump: String,
    },
    MisplacedRepeatCount,
    EmptyBar,
    BarRepeatNotAlone,
    NothingToRepeat,
    HoldWithNothing,
    NoOctave {
        note: String,
    },

    // Checks on the whole piece.
    BeatCount {
        line: String,
        bar: usize,
        found: Ratio,
        expected: Ratio,
        meter: String,
    },
    PickupBeats {
        line: String,
        found: Ratio,
        expected: Ratio,
    },
    ChordsOffBeat {
        line: String,
        bar: usize,
        chords: usize,
        beats: Ratio,
    },
    JumpWithoutMarker {
        line: String,
        jump: String,
        bar: usize,
        marker: String,
    },
    RepeatsNeverEnd {
        line: String,
    },
    StrumWithoutChords {
        part: String,
    },
    UnknownPattern {
        name: String,
    },
    UnknownTarget {
        name: String,
    },
    /// `hh: out`: out, in and levels are for parts, and `hh` is a line.
    LineNotPart {
        line: String,
        part: String,
    },
    UnknownSection {
        name: String,
    },
    UnknownParam {
        name: String,
        closest: Option<String>,
    },
    /// A motif that uses itself, directly or through others.
    MotifLoop {
        name: String,
    },
    /// A motif written with bar lines.
    MotifWithBars,
    /// `{a2 e3 a e}`: braces with a single option.
    BracesOneOption {
        inner: String,
    },
    /// `from serie` names no row, motif or vector.
    UnknownRow {
        name: String,
    },
    /// `serie.X3`: not a form of a row.
    BadRowForm {
        form: String,
    },
    /// A row's token is not a note.
    BadRowNote {
        text: String,
    },
    /// A twelve-note row repeats a pitch class.
    RowRepeats {
        note: String,
    },
    /// `temas.9` in a list of fewer melodies.
    ListIndex {
        name: String,
        index: usize,
        count: usize,
    },
    /// `from` with no `o` in the rhythm.
    NoPlaceholders,
    /// A chain names a voice or an effect that does not exist.
    UnknownSound {
        name: String,
        closest: Option<String>,
    },
    ParamOutOfRange {
        name: String,
        value: f64,
        min: f64,
        max: f64,
    },
    HairpinWithoutTarget {
        line: String,
    },
    DuplicateLine {
        name: String,
    },
    SameBarChange {
        bar: i64,
        what: Change,
    },
    BadUnit {
        unit: String,
        name: String,
    },
    /// A word before `:` that stands for a header: `andamento: 120`.
    UnknownHeader {
        word: String,
        suggestion: String,
    },
    /// `bass: 120`: nothing a part can be told.
    BadPartCommand {
        part: String,
    },
    /// A misspelt keyword: `ply groove`.
    UnknownWord {
        word: String,
        suggestion: String,
    },
    /// `riff.foo`: a form a motif does not have.
    UnknownMotifForm {
        name: String,
        form: String,
    },
    /// `temas.foo`: something a list cannot pick.
    UnknownListPick {
        name: String,
        pick: String,
    },
    /// `every 4 bars: melody = …`, or `at bar` before a line inside a
    /// pattern or section.
    LineChangeOnlyAtBar,
    /// `groove` with a name that is not one of the grooves.
    UnknownGroove {
        name: String,
        closest: Option<String>,
        names: String,
    },
    /// `at bar 9: groove house`: a groove writes lines, which do not
    /// change at a time this way.
    GrooveOnlyBare,
    /// A groove in a piece that is not in 4/4.
    GrooveMeter,
    /// `-> tube -> drive`: the valve is Manguebyte's drive stage.
    TubeAndDrive,
    /// A degree written as a note beyond what a melody reaches.
    DegreeRange {
        degree: i32,
    },
    /// A letter a percussion instrument does not play.
    UnknownStroke {
        ch: char,
        instrument: crate::ast::Perc,
    },
    /// `7/8 = 2+3`: groups that do not add up to the meter.
    BadMeterGroups {
        text: String,
        units: u32,
    },
    /// `from bar 16 to 9:`
    BadRange {
        from: i64,
        to: i64,
    },
    /// `from bar 9 to 16: tempo 140`: tempo, meter and key hold until the
    /// next change.
    FrameInRange,
    /// `at bar 9 beat 3: meter 3/4`
    FrameAtBeat,
    /// `at bar 9 beat 5:` in a bar of four beats.
    BeatOutOfBar {
        bar: i64,
        beat: f64,
        beats: Ratio,
    },
    /// `b(3)`, `b(3,x)`: a Euclidean rhythm written wrong.
    BadEuclidForm {
        text: String,
    },
    /// `b(9,8)`: more hits than steps, or steps that cannot be.
    BadEuclid {
        hits: i64,
        steps: i64,
    },
    /// `arp = up 16ths 9 octaves`
    ArpOctaves {
        count: i64,
    },
    /// An arpeggiator in a part with no chords line.
    ArpWithoutChords {
        part: String,
    },
    /// `duck by kick 150%`
    DuckAmount {
        amount: f64,
    },
    /// `hh.fast 1.5`, `bass.slow 0`
    BadSpeed {
        verb: String,
        times: f64,
    },
    /// `pattern groove { … }` written twice.
    DuplicateGroup {
        name: String,
        section: bool,
    },
    /// `motif e = …`: a definition that would hide a note.
    DefinitionLikeANote {
        name: String,
        what: Defined,
    },
    /// `hh.rotate 1.5`, `bass.transpose -1.5`
    NotWhole {
        verb: String,
        value: f64,
    },
    /// `hh.density 0.5`: half a percent, surely meant as half.
    DensityFraction {
        value: f64,
    },
    /// `| temas.random c4 |`, `| riff temas.all |`: a list's draw or all its
    /// melodies sharing a bar with other beats.
    ListMelodyInBeat {
        name: String,
        pick: String,
        random: bool,
    },
    /// `every 4 bars: play fill once`: `every` plays it once each time
    /// already.
    EveryOnce,
    // ---- Values and expressions (phase 1) ----
    /// A number that does not fit: too many digits, or arithmetic too big.
    TooBig {
        text: String,
    },
    /// `seja raiz = lá`: a note in a value needs its octave.
    NoteWithoutOctave {
        note: String,
    },
    /// `seja a = b + 1`, `seja b = a`.
    ValueCycle {
        names: String,
    },
    /// A name that is no value.
    UnknownValue {
        name: String,
        closest: Option<String>,
    },
    /// `seção` before conditions exist.
    SectionNotYet,
    /// Two kinds that do not go together, such as a note and a duration:
    /// what the sum does, and the two values it found.
    KindsMixed {
        op: crate::expr::Op,
        left: crate::expr::Val,
        right: crate::expr::Val,
    },
    /// `-raiz`: a note has no minus sign.
    NoteNegative,
    /// `lá2 Hz`: a unit goes after a number.
    UnitAfter {
        got: crate::expr::Val,
    },
    /// `dó4 + 1.5`
    NoteFraction,
    /// `dó4 + mi4`
    NotesAdded,
    /// `300 Hz + 20 ms`, `1 compasso + 2 tempos`
    UnitsDiffer {
        left: crate::expr::Val,
        right: crate::expr::Val,
    },
    /// `1 tempo + 2`: the side that has a unit.
    MissingUnit {
        with: crate::expr::Val,
    },
    /// `dó4 * 2`
    NoteTimes,
    /// `passo / 0`
    DivideByZero,
    /// `compasso mod 0`, `compasso mod 1.5`
    BadMod,
    /// `seja = 3`
    LetNoName,
    /// `seja raiz lá2`
    LetNoEquals {
        name: String,
    },
    /// `seja raiz =`
    LetEmpty {
        name: String,
    },
    /// `seja mi = 3`
    ValueLikeANote {
        name: String,
    },
    /// `seja tempo = 3`
    ValueLikeAKeyword {
        name: String,
    },
    /// `seja baixo = 3` when `baixo` names something already.
    ValueNameUsed {
        name: String,
        by: Used,
    },
    /// A value defined twice.
    ValueTwice {
        name: String,
    },
    /// A built-in where the number must be fixed: a time, the frame, a
    /// transformation, a length.
    FixedNeeded {
        builtin: String,
    },
    /// `volta` where there is no round to count.
    LoopWithoutRound,
    /// `tempo` (the beat) outside a bar.
    BeatOutsideBar,
    /// `no compasso 9: seja x = 3`
    LetWithTime,
    /// `seja baixo.volume = 1`
    LetDotted {
        path: String,
    },
    /// `melodia = raiz`
    LineFromValue {
        line: String,
        value: String,
    },
    /// `toque raiz`
    PlayValue {
        name: String,
    },
    /// `baixo.volume * 2` in an expression.
    ParamInExpression {
        path: String,
    },
    /// A note computed above or below the keyboard, at some bar.
    NoteOffKeyboard {
        bar: i64,
    },
    /// `x = 3` and `x` read in an expression.
    ParamNotValue {
        name: String,
    },
    /// `.transpose 2` without a unit.
    TransposeUnit {
        steps: i64,
    },
    /// `[mi4 ré]` and `x4` apart in a bar.
    SpacedRepeat {
        text: String,
    },
    /// A value of the wrong kind where it is used: a note where a number
    /// goes, a number where a note goes.
    WrongKind {
        want: Wanted,
        /// What was found there, when it is known.
        got: Option<crate::expr::Val>,
    },
    // ---- Functions and loops (phase 2) ----
    /// `subida()` for `motif subida(n)`, or `subida(1, 2)`.
    ArityMismatch {
        name: String,
        want: usize,
        got: usize,
    },
    /// `riff+volta.inv`: a move that reads the music goes last.
    LateShiftLast,
    /// `motif a = b`, `motif b = a`.
    MotifCycle {
        names: String,
    },
    /// `motif subida(n, n)`, `motif subida(mi)`: a parameter's name.
    BadParam {
        name: String,
    },
    /// `every 2 beats: play fill`: beats are for a moving parameter.
    EveryBeatsMotion,
    /// `every 2 beats: x = a -> b over 3 beats`: the motion does not fit.
    EveryBeatsTooShort {
        beats: i64,
    },
    /// A loop's header written wrong.
    LoopShape,
    /// A loop with more rounds than may be.
    LoopTooLong {
        most: usize,
    },
    /// All the loops of a piece together go too far.
    LoopsTooLong {
        most: usize,
    },
    /// `seja` inside a loop.
    LetInLoop,
    /// `para i de 1 a 4:` with nothing after it.
    LoopEmpty,
    /// `levada = d u`: `levada` is the ready-made groove.
    LevadaLine,
    // ---- Conditions (phase 3) ----
    /// `acaso 150%`, `acaso dó4`
    ChancePercent,
    /// `se volta:`, `se:`: no comparison.
    NotACondition,
    /// `se volta = 2:`
    SingleEquals,
    /// `seção == refrao` with no such section.
    NoSuchSection {
        name: String,
        closest: Option<String>,
    },
    /// `seção < refrão`
    SectionOrder,
    /// `par(1.5)`
    ParityWhole {
        got: crate::expr::Val,
    },
    /// `dó4 == 2 tempos`
    CompareKinds {
        left: crate::expr::Val,
        right: crate::expr::Val,
    },
    /// `se volta == 2:` with nothing after it.
    IfEmpty,
    /// `senão` with no `se` before it.
    ElseWithoutIf,
    /// `se …: melodia = | … |`, a motion, a tempo: what `se` cannot hold.
    CondKind,
    /// `se …: no compasso 9: …`: `se` chooses the bars already.
    CondWithTime,
    /// `mostrar` inside a pattern or a section.
    PrintInBlock,
    /// `mostrar riff`: `mostrar` shows values, and `riff` is a motif.
    ShowNotValue {
        name: String,
        by: Used,
    },
    /// `| se …: a b senão: c |`: the two ways must take the same beats.
    IfBeats {
        then: usize,
        otherwise: usize,
    },
}

/// What a name already names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Used {
    Part,
    Line,
    Pattern,
    Section,
    Motif,
    Row,
    List,
}

/// What a place takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wanted {
    Number,
    WholeNumber,
    Note,
    Duration,
}

fn used_pt(u: Used) -> &'static str {
    match u {
        Used::Part => "uma parte",
        Used::Line => "uma linha",
        Used::Pattern => "um padrão",
        Used::Section => "uma seção",
        Used::Motif => "um motivo",
        Used::Row => "uma série",
        Used::List => "uma lista",
    }
}

fn used_es(u: Used) -> &'static str {
    match u {
        Used::Part => "una parte",
        Used::Line => "una línea",
        Used::Pattern => "un patrón",
        Used::Section => "una sección",
        Used::Motif => "un motivo",
        Used::Row => "una serie",
        Used::List => "una lista",
    }
}

fn used_en(u: Used) -> &'static str {
    match u {
        Used::Part => "a part",
        Used::Line => "a line",
        Used::Pattern => "a pattern",
        Used::Section => "a section",
        Used::Motif => "a motif",
        Used::Row => "a row",
        Used::List => "a list",
    }
}

fn wanted(w: Wanted, lang: Lang) -> &'static str {
    match (w, lang) {
        (Wanted::Number, Lang::Pt) => "um número",
        (Wanted::Number, Lang::Es) => "un número",
        (Wanted::Number, Lang::En) => "a number",
        (Wanted::WholeNumber, Lang::Pt) => "um número inteiro",
        (Wanted::WholeNumber, Lang::Es) => "un número entero",
        (Wanted::WholeNumber, Lang::En) => "a whole number",
        (Wanted::Note, Lang::Pt) => "uma nota (como `lá2`) ou um grau (como `5`)",
        (Wanted::Note, Lang::Es) => "una nota (como `la2`) o un grado (como `5`)",
        (Wanted::Note, Lang::En) => "a note (such as `a2`) or a degree (such as `5`)",
        (Wanted::Duration, Lang::Pt) => "uma duração, como `2 tempos`",
        (Wanted::Duration, Lang::Es) => "una duración, como `2 tiempos`",
        (Wanted::Duration, Lang::En) => "a length, such as `2 beats`",
    }
}

/// What a value is, with the value: `uma nota (lá2)`.
pub fn kind(v: crate::expr::Val, lang: Lang) -> String {
    use crate::expr::{Measure, Val};
    let what = match (v, lang) {
        (Val::Num(_), Lang::Pt) => "um número",
        (Val::Num(_), Lang::Es) => "un número",
        (Val::Num(_), Lang::En) => "a number",
        (Val::Note(_), Lang::Pt) => "uma nota",
        (Val::Note(_), Lang::Es) => "una nota",
        (Val::Note(_), Lang::En) => "a note",
        (Val::Semitones(_), Lang::Pt) => "semitons",
        (Val::Semitones(_), Lang::Es) => "semitonos",
        (Val::Semitones(_), Lang::En) => "semitones",
        (Val::Degrees(_), Lang::Pt) => "graus",
        (Val::Degrees(_), Lang::Es) => "grados",
        (Val::Degrees(_), Lang::En) => "degrees",
        (Val::Duration(..), Lang::Pt) => "uma duração",
        (Val::Duration(..), Lang::Es) => "una duración",
        (Val::Duration(..), Lang::En) => "a length",
        (Val::Quantity(_, Measure::Hz), Lang::Pt) => "uma frequência",
        (Val::Quantity(_, Measure::Hz), Lang::Es) => "una frecuencia",
        (Val::Quantity(_, Measure::Hz), Lang::En) => "a frequency",
        (Val::Quantity(_, Measure::Ms), Lang::Pt) => "um tempo em milissegundos",
        (Val::Quantity(_, Measure::Ms), Lang::Es) => "un tiempo en milisegundos",
        (Val::Quantity(_, Measure::Ms), Lang::En) => "a time in milliseconds",
        (Val::Quantity(_, Measure::Db), Lang::Pt) => "um nível em decibéis",
        (Val::Quantity(_, Measure::Db), Lang::Es) => "un nivel en decibelios",
        (Val::Quantity(_, Measure::Db), Lang::En) => "a level in decibels",
        (Val::Percent(_), Lang::Pt) => "uma porcentagem",
        (Val::Percent(_), Lang::Es) => "un porcentaje",
        (Val::Percent(_), Lang::En) => "a percentage",
    };
    format!("{what} ({})", crate::expr::say(v, lang))
}

fn op_pt(op: crate::expr::Op) -> &'static str {
    use crate::expr::Op;
    match op {
        Op::Add => "somar",
        Op::Sub => "subtrair",
        Op::Mul => "multiplicar",
        Op::Div => "dividir",
        Op::Mod => "tirar o resto (`mod`) de",
    }
}

fn op_es(op: crate::expr::Op) -> &'static str {
    use crate::expr::Op;
    match op {
        Op::Add => "sumar",
        Op::Sub => "restar",
        Op::Mul => "multiplicar",
        Op::Div => "dividir",
        Op::Mod => "sacar el resto (`mod`) de",
    }
}

fn op_en(op: crate::expr::Op) -> &'static str {
    use crate::expr::Op;
    match op {
        Op::Add => "adding",
        Op::Sub => "subtracting",
        Op::Mul => "multiplying",
        Op::Div => "dividing",
        Op::Mod => "taking the remainder (`mod`) of",
    }
}

/// What goes with what, for each kind of sum.
fn mixed_hint(op: crate::expr::Op, lang: Lang) -> &'static str {
    use crate::expr::Op;
    match (op, lang) {
        (Op::Add | Op::Sub, Lang::Pt) => {
            "números vão com números, notas com graus (`+2`) ou semitons (`+2 st`), durações com durações"
        }
        (Op::Add | Op::Sub, Lang::Es) => {
            "números van con números, notas con grados (`+2`) o semitonos (`+2 st`), duraciones con duraciones"
        }
        (Op::Add | Op::Sub, Lang::En) => {
            "numbers go with numbers, notes with degrees (`+2`) or semitones (`+2 st`), lengths with lengths"
        }
        (Op::Mul | Op::Div, Lang::Pt) => {
            "multiplica-se e divide-se por um número, como `2 tempos * 3`"
        }
        (Op::Mul | Op::Div, Lang::Es) => {
            "se multiplica y se divide por un número, como `2 tiempos * 3`"
        }
        (Op::Mul | Op::Div, Lang::En) => {
            "things are multiplied and divided by a number, such as `2 beats * 3`"
        }
        (Op::Mod, Lang::Pt) => "`mod` é entre números, como `compasso mod 4`",
        (Op::Mod, Lang::Es) => "`mod` es entre números, como `compás mod 4`",
        (Op::Mod, Lang::En) => "`mod` is between numbers, such as `bar mod 4`",
    }
}

fn maybe_pt(closest: &Option<String>) -> String {
    closest
        .as_ref()
        .map_or(String::new(), |c| format!("; você quis dizer `{c}`?"))
}

fn maybe_es(closest: &Option<String>) -> String {
    closest
        .as_ref()
        .map_or(String::new(), |c| format!("; ¿quisiste decir `{c}`?"))
}

fn maybe_en(closest: &Option<String>) -> String {
    closest
        .as_ref()
        .map_or(String::new(), |c| format!("; did you mean `{c}`?"))
}

fn defined_en(d: Defined) -> &'static str {
    match d {
        Defined::Motif => "a motif",
        Defined::Row => "a row",
        Defined::List => "a list",
    }
}

fn defined_pt(d: Defined) -> &'static str {
    match d {
        Defined::Motif => "um motivo",
        Defined::Row => "uma série",
        Defined::List => "uma lista",
    }
}

fn defined_es(d: Defined) -> &'static str {
    match d {
        Defined::Motif => "un motivo",
        Defined::Row => "una serie",
        Defined::List => "una lista",
    }
}

fn count_pt(n: usize, one: &str, many: &str) -> String {
    match n {
        0 => format!("nenhum {one}"),
        1 => format!("1 {one}"),
        n => format!("{n} {many}"),
    }
}

fn count_es(n: usize) -> String {
    match n {
        0 => "ningún valor".into(),
        1 => "1 valor".into(),
        n => format!("{n} valores"),
    }
}

fn count_en(n: usize) -> String {
    match n {
        0 => "no value".into(),
        1 => "1 value".into(),
        n => format!("{n} values"),
    }
}

/// How a call with `n` arguments is written: `subida(…)`, `virada(…, …)`.
fn call_shape(name: &str, n: usize) -> String {
    if n == 0 {
        format!("`{name}`")
    } else {
        format!("`{name}({})`", vec!["…"; n].join(", "))
    }
}

/// A whole number with its sign: `+7`, `-12`.
fn signed(n: i64) -> String {
    if n < 0 {
        n.to_string()
    } else {
        format!("+{n}")
    }
}

/// A number as a musician writes it: `1,5` in Portuguese and Spanish.
fn comma(v: f64) -> String {
    v.to_string().replace('.', ",")
}

/// A share of a volume as a percentage: 1.5 is `150%`.
fn amount_text(amount: f64) -> String {
    format!("{}%", (amount * 10000.0).round() / 100.0)
}

fn beats_en(n: Ratio) -> String {
    if n == Ratio::ONE {
        "1 beat".into()
    } else {
        format!("{n} beats")
    }
}

fn beats_es(n: Ratio) -> String {
    if n == Ratio::ONE {
        "1 tiempo".into()
    } else {
        format!("{n} tiempos")
    }
}

fn beats_pt(n: Ratio) -> String {
    if n == Ratio::ONE {
        "1 tempo".into()
    } else {
        format!("{n} tempos")
    }
}

impl Message {
    /// The message in words, in the given language.
    pub fn text(&self, lang: Lang) -> String {
        use Lang::*;
        use Message::*;
        match (self, lang) {
            (UnclosedBlock { name }, En) => {
                format!("the block `{name}` opens with {{ but is never closed with }}")
            }
            (UnclosedBlock { name }, Pt) => {
                format!("o bloco `{name}` abre com {{ mas nunca fecha com }}")
            }
            (StrayClose, En) => "this } closes nothing".into(),
            (StrayClose, Pt) => "este } não fecha nada".into(),

            (UnknownLine, En) => "I don't understand this line".into(),
            (UnknownLine, Pt) => "não entendi esta linha".into(),
            (Expected { what, after }, En) => {
                format!("{} is missing after `{after}`", what.words(En))
            }
            (Expected { what, after }, Pt) => {
                format!("falta {} depois de `{after}`", what.words(Pt))
            }
            (Unexpected { text }, En) => format!("`{text}` does not belong here"),
            (Unexpected { text }, Pt) => format!("`{text}` não cabe aqui"),
            (BadMeter { text }, En) => format!(
                "`{text}` is not a meter: write two numbers like 4/4 or 6/8, the lower one 1, 2, 4, 8, 16 or 32"
            ),
            (BadMeter { text }, Pt) => format!(
                "`{text}` não é uma fórmula de compasso: escreva dois números como 4/4 ou 6/8, o de baixo 1, 2, 4, 8, 16 ou 32"
            ),
            (TempoOutOfRange { bpm }, En) => {
                format!("a tempo of {bpm} is outside 10 to 400 beats per minute")
            }
            (TempoOutOfRange { bpm }, Pt) => {
                format!("o andamento {bpm} está fora de 10 a 400 batidas por minuto")
            }
            (UnknownKey { text }, En) => {
                format!("`{text}` is not a key; write it like `A minor` or `F# major`")
            }
            (UnknownTuning { text }, En) => format!(
                "`{text}` is not a tuning; write a temperament (`werckmeister iii`, `meantone in D`, `just`), equal steps (`19-edo`), or the pitch of A (`A = 415 Hz`)"
            ),
            (UnknownTuning { text }, Pt) => format!(
                "`{text}` não é uma afinação; escreva um temperamento (`werckmeister iii`, `mesotônica em ré`, `justa`), passos iguais (`19-edo`) ou a altura do lá (`lá = 415 Hz`)"
            ),
            (UnknownKey { text }, Pt) => {
                format!("`{text}` não é um tom; escreva como `A minor` ou `F# major`")
            }
            (DuplicateHeader { name }, En) => {
                format!("`{name}:` is set twice; the last one counts")
            }
            (DuplicateHeader { name }, Pt) => {
                format!("`{name}:` aparece duas vezes; vale a última")
            }
            (BadPickup { beat, beats }, En) => {
                format!("a bar of {beats} beats has no beat {beat} to start on")
            }
            (BadPickup { beat, beats }, Pt) => {
                format!("um compasso de {beats} tempos não tem tempo {beat} para começar")
            }
            (BarZero, En) => "bars are counted from 1".into(),
            (BarZero, Pt) => "os compassos contam a partir de 1".into(),
            (
                MissingNumber {
                    name,
                    example,
                    every_part,
                },
                En,
            ) => {
                let mut s = format!("a number is missing after `{name} =`");
                if let Some(e) = example {
                    s += &format!("; for example `{name} = {e}`");
                }
                if *every_part {
                    s += " (with no part name, it holds for every part)";
                }
                s
            }
            (
                MissingNumber {
                    name,
                    example,
                    every_part,
                },
                Pt,
            ) => {
                let mut s = format!("falta o número depois de `{name} =`");
                if let Some(e) = example {
                    s += &format!("; por exemplo `{name} = {e}`");
                }
                if *every_part {
                    s += " (sem nome de parte, vale para todas as partes)";
                }
                s
            }
            (EmptyLine { name }, En) => {
                format!("the line `{name}` is empty: write its music after the `=`")
            }
            (EmptyLine { name }, Pt) => {
                format!("a linha `{name}` está vazia: escreva a música depois do `=`")
            }
            (EmptyDefinition { name, row: false }, En) => {
                format!("the motif `{name}` is empty: write its notes after the `=`")
            }
            (EmptyDefinition { name, row: false }, Pt) => {
                format!("o motivo `{name}` está vazio: escreva as notas depois do `=`")
            }
            (EmptyDefinition { name, row: true }, En) => {
                format!("the row `{name}` is empty: write its notes after the `=`")
            }
            (EmptyDefinition { name, row: true }, Pt) => {
                format!("a série `{name}` está vazia: escreva as notas depois do `=`")
            }

            (UnclosedBracket { open }, En) => format!("this {open} is never closed"),
            (UnclosedBracket { open }, Pt) => format!("este {open} nunca fecha"),
            (UnexpectedChar { ch }, En) => format!("`{ch}` has no meaning here"),
            (UnexpectedChar { ch }, Pt) => format!("`{ch}` não tem significado aqui"),
            (UnknownNote { text }, En) => format!(
                "`{text}` is not a note: notes are c d e f g a b, or dó ré mi fá sol lá si, with an octave such as c4"
            ),
            (UnknownNote { text }, Pt) => format!(
                "`{text}` não é uma nota: as notas são dó ré mi fá sol lá si, ou c d e f g a b, com a oitava, como dó4"
            ),
            (GluedNotes { first, second }, En) => format!(
                "two notes are written together in one beat; put them in brackets: `[{first} {second}]`"
            ),
            (GluedNotesInGroup { first, second }, En) => format!(
                "two notes are written together; put a space between them: `{first} {second}`"
            ),
            (GluedNotesInGroup { first, second }, Pt) => {
                format!("duas notas estão coladas; separe com um espaço: `{first} {second}`")
            }
            (GluedNotes { first, second }, Pt) => format!(
                "duas notas estão coladas num tempo; escreva entre colchetes: `[{first} {second}]`"
            ),
            (UnknownDrum { ch }, En) => format!(
                "`{ch}` is not a drum symbol: c closed hi-hat, o open hi-hat, b bass drum, s snare, r ride, x crash, t high tom, m mid tom, f floor tom, k side stick (rim), p hand clap"
            ),
            (UnknownDrum { ch }, Pt) => format!(
                "`{ch}` não é um símbolo de bateria: c chimbal fechado, o chimbal aberto, b bumbo, s caixa, r condução, x ataque, t tom agudo, m tom médio, f surdo, k aro, p palma"
            ),
            (UnknownStrum { ch }, En) => format!(
                "`{ch}` is not a strum symbol: d down, u up, m muted, g a tap on the top (golpe), t down and golpe together, - the hand passes, _ let it ring"
            ),
            (UnknownStrum { ch }, Pt) => format!(
                "`{ch}` não é um símbolo de batida: d para baixo, u para cima, m abafado, g golpe no tampo, t para baixo com golpe, - a mão passa, _ deixa soar"
            ),
            (UnknownChord { text }, En) => format!("`{text}` is not a chord symbol I know"),
            (UnknownChord { text }, Pt) => format!("não conheço a cifra `{text}`"),
            (UnknownMark { word }, En) => format!(
                "`{word}:` is neither a dynamic (ppp pp p mp mf f ff fff sfz fp) nor a marker (segno: fine: coda:)"
            ),
            (UnknownMark { word }, Pt) => format!(
                "`{word}:` não é uma dinâmica (ppp pp p mp mf f ff fff sfz fp) nem um sinal (segno: fine: coda:)"
            ),
            (ChanceRange { percent }, En) => {
                format!("a chance of {percent}% is not between 0% and 100%")
            }
            (ChanceRange { percent }, Pt) => {
                format!("uma chance de {percent}% não fica entre 0% e 100%")
            }
            (DynamicBeforeNothing, En) => "a dynamic mark goes right before a note".into(),
            (DynamicBeforeNothing, Pt) => "a marca de dinâmica vai logo antes de uma nota".into(),
            (UnknownTechnique { word, closest }, En) => match closest {
                Some(c) => format!("`:{word}` is not a technique I know; did you mean `:{c}`?"),
                None => format!(
                    "`:{word}` is not a technique I know: `:tr` trill, `:mord` and `:mordi` mordents, `:arp` a rolled chord"
                ),
            },
            (UnknownTechnique { word, closest }, Pt) => match closest {
                Some(c) => format!("não conheço a técnica `:{word}`; seria `:{c}`?"),
                None => format!(
                    "não conheço a técnica `:{word}`: `:tr` trinado, `:mord` e `:mordi` mordentes, `:arp` acorde arpejado"
                ),
            },
            (OrnamentNeedsNote { word }, En) => format!(
                "`:{word}` goes after a note: it plays the note's neighbour in the key, and a drum or a strum has none"
            ),
            (OrnamentNeedsNote { word }, Pt) => format!(
                "`:{word}` vai depois de uma nota: ele toca a vizinha dela na tonalidade, e um tambor ou uma batida não tem vizinha"
            ),
            (GraceBeforeNothing, En) => {
                "a grace note, written with a backtick (`), goes right before the note it leads into".into()
            }
            (GraceBeforeNothing, Pt) => {
                "a nota de graça, escrita com crase (`), vai logo antes da nota em que ela cai".into()
            }
            (EmptyBrackets, En) => "these brackets are empty".into(),
            (EmptyBrackets, Pt) => "estes colchetes estão vazios".into(),
            (EmptyChoice, En) => "one of the choices between { } is empty".into(),
            (EmptyChoice, Pt) => "uma das escolhas entre { } está vazia".into(),
            (MisplacedMarker { marker }, En) => {
                format!("`{marker}:` goes at the start of a bar")
            }
            (MisplacedMarker { marker }, Pt) => {
                format!("`{marker}:` vai no começo de um compasso")
            }
            (MisplacedJump { jump }, En) => {
                format!("`{jump}` goes at the end of a bar, just before the bar line")
            }
            (MisplacedJump { jump }, Pt) => {
                format!("`{jump}` vai no fim de um compasso, logo antes da barra")
            }
            (MisplacedRepeatCount, En) => "a repeat count such as `x4` goes right after :|".into(),
            (MisplacedRepeatCount, Pt) => {
                "o número de vezes, como `x4`, vai logo depois de :|".into()
            }
            (EmptyBar, En) => "this bar is empty; write rests in it, like `- - - -`".into(),
            (EmptyBar, Pt) => "este compasso está vazio; escreva pausas, como `- - - -`".into(),
            (BarRepeatNotAlone, En) => {
                "`%` stands for a whole bar and goes alone between bar lines".into()
            }
            (BarRepeatNotAlone, Pt) => {
                "`%` vale um compasso inteiro e fica sozinho entre as barras".into()
            }
            (NothingToRepeat, En) => "there is no bar before this `%` to repeat".into(),
            (NothingToRepeat, Pt) => "não há compasso antes deste `%` para repetir".into(),
            (HoldWithNothing, En) => "this `_` has no note before it to hold".into(),
            (HoldWithNothing, Pt) => "este `_` não tem nota antes para sustentar".into(),
            (NoOctave { note }, En) => format!(
                "`{note}` has no octave and no note before it gives one, so it is taken as {note}4"
            ),
            (NoOctave { note }, Pt) => {
                format!("`{note}` está sem oitava e nenhuma nota antes dá uma, então vale {note}4")
            }

            (
                BeatCount {
                    line,
                    bar,
                    found,
                    expected: _,
                    meter,
                },
                En,
            ) => format!(
                "bar {bar} of `{line}` has {}, but the meter is {meter}",
                beats_en(*found)
            ),
            (
                BeatCount {
                    line,
                    bar,
                    found,
                    expected: _,
                    meter,
                },
                Pt,
            ) => format!(
                "o compasso {bar} de `{line}` tem {}, mas a fórmula de compasso é {meter}",
                beats_pt(*found)
            ),
            (
                PickupBeats {
                    line,
                    found,
                    expected,
                },
                En,
            ) => format!(
                "the pickup of `{line}` has {}, but the pickup leaves room for {}",
                beats_en(*found),
                beats_en(*expected)
            ),
            (
                PickupBeats {
                    line,
                    found,
                    expected,
                },
                Pt,
            ) => format!(
                "a anacruse de `{line}` tem {}, mas o pickup deixa lugar para {}",
                beats_pt(*found),
                beats_pt(*expected)
            ),
            (
                ChordsOffBeat {
                    line,
                    bar,
                    chords,
                    beats,
                },
                En,
            ) => format!(
                "bar {bar} of `{line}` shares {} among {chords} chords, which does not fall on the beats; hold with _ to say how long each lasts, like `Am _ F _`",
                beats_en(*beats)
            ),
            (
                ChordsOffBeat {
                    line,
                    bar,
                    chords,
                    beats,
                },
                Pt,
            ) => format!(
                "o compasso {bar} de `{line}` divide {} entre {chords} acordes, o que não cai nos tempos; use _ para dizer quanto dura cada um, como `Am _ F _`",
                beats_pt(*beats)
            ),
            (
                JumpWithoutMarker {
                    line,
                    jump,
                    bar,
                    marker,
                },
                En,
            ) => format!("there is a {jump} at bar {bar} of `{line}` but no {marker} for it"),
            (
                JumpWithoutMarker {
                    line,
                    jump,
                    bar,
                    marker,
                },
                Pt,
            ) => {
                format!("há um {jump} no compasso {bar} de `{line}`, mas nenhum {marker} para ele")
            }
            (RepeatsNeverEnd { line }, En) => {
                format!("the repeats and jumps of `{line}` never come to an end")
            }
            (RepeatsNeverEnd { line }, Pt) => {
                format!("as repetições e saltos de `{line}` não chegam ao fim")
            }
            (StrumWithoutChords { part }, En) => format!(
                "the strum of `{part}` has no chords to play; add a line `chords = | Am | F |`"
            ),
            (StrumWithoutChords { part }, Pt) => format!(
                "a batida de `{part}` não tem acordes para tocar; acrescente uma linha `chords = | Am | F |`"
            ),
            (UnknownPattern { name }, En) => format!("there is no pattern called `{name}`"),
            (UnknownPattern { name }, Pt) => format!("não existe padrão chamado `{name}`"),
            (UnknownTarget { name }, En) => {
                format!("there is no part, line or pattern called `{name}`")
            }
            (UnknownTarget { name }, Pt) => {
                format!("não existe parte, linha ou padrão chamado `{name}`")
            }
            (LineNotPart { line, part }, En) => format!(
                "`{line}` is a line of the part `{part}`; out, in and levels are for a whole part: `{part}:`"
            ),
            (LineNotPart { line, part }, Pt) => format!(
                "`{line}` é uma linha da parte `{part}`; out, in e dinâmica valem para a parte inteira: `{part}:`"
            ),
            (UnknownSection { name }, En) => format!("there is no section called `{name}`"),
            (UnknownSection { name }, Pt) => format!("não existe seção chamada `{name}`"),
            (MotifLoop { name }, En) => format!("the motif `{name}` uses itself, so it would never end"),
            (MotifLoop { name }, Pt) => format!("o motivo `{name}` usa a si mesmo e nunca terminaria"),
            (BracesOneOption { inner }, En) => format!("braces choose between options split by `|`, as in `{{a|b}}`; to group notes in one beat, use brackets: `[{inner}]` (and `[{inner}]x4` to repeat it)"),
            (BracesOneOption { inner }, Pt) => format!("chaves escolhem entre opções separadas por `|`, como `{{a|b}}`; para agrupar notas num tempo, use colchetes: `[{inner}]` (e `[{inner}]x4` para repetir)"),
            (MotifWithBars, En) => "a motif is a few beats, without bar lines; for whole bars, use a list".into(),
            (MotifWithBars, Pt) => "um motivo é um trecho de tempos, sem barras de compasso; para compassos inteiros, use uma lista".into(),
            (UnknownRow { name }, En) => format!("there is no row, motif or list of notes called `{name}`"),
            (UnknownRow { name }, Pt) => format!("não existe série, motivo ou vetor de notas chamado `{name}`"),
            (BadRowForm { form }, En) => format!("`{form}` is not a form of a row: use P, I, R or RI with a number from 0 to 11, as in serie.RI3"),
            (BadRowForm { form }, Pt) => format!("`{form}` não é uma forma de série: use P, I, R ou RI com um número de 0 a 11, como em serie.RI3"),
            (BadRowNote { text }, En) => format!("`{text}` is not a note of a row: use 0 to 11 or a note name, such as c, eb4 or dó"),
            (BadRowNote { text }, Pt) => format!("`{text}` não é uma nota de série: use 0 a 11 ou um nome de nota, como dó, mib4 ou c"),
            (RowRepeats { note }, En) => format!("this twelve-note row repeats `{note}`; a twelve-tone row uses each of the twelve notes once"),
            (RowRepeats { note }, Pt) => format!("esta série de doze notas repete `{note}`; uma série dodecafônica usa cada uma das doze notas uma vez"),
            (ListIndex { name, index, count }, En) => format!("the list `{name}` has {count} melodies, so there is no number {index}"),
            (ListIndex { name, index, count }, Pt) => format!("a lista `{name}` tem {count} melodias, então não existe a de número {index}"),
            (NoPlaceholders, En) => "this line takes notes from a row but has no `o` to put them in".into(),
            (NoPlaceholders, Pt) => "esta linha pega notas de uma série, mas não tem nenhum `o` para colocá-las".into(),
            (UnknownSound { name, closest }, En) => match closest {
                Some(c) => format!(
                    "there is no voice or effect called `{name}`; did you mean `{c}`? The Sounds panel lists them all"
                ),
                None => format!(
                    "there is no voice or effect called `{name}`; the Sounds panel lists them all"
                ),
            },
            (UnknownSound { name, closest }, Pt) => match closest {
                Some(c) => format!(
                    "não existe som ou efeito chamado `{name}`; seria `{c}`? O painel Sons mostra todos"
                ),
                None => {
                    format!("não existe som ou efeito chamado `{name}`; o painel Sons mostra todos")
                }
            },
            (UnknownParam { name, closest }, En) => match closest {
                Some(c) => format!("`{name}` is not a parameter I know; did you mean `{c}`?"),
                None => format!("`{name}` is not a parameter I know yet, so it gets no knob"),
            },
            (UnknownParam { name, closest }, Pt) => match closest {
                Some(c) => format!("não conheço o parâmetro `{name}`; seria `{c}`?"),
                None => format!("ainda não conheço o parâmetro `{name}`, então ele fica sem knob"),
            },
            (UnknownHeader { word, suggestion }, En) => {
                format!("I do not know `{word}:`; did you mean `{suggestion}:`?")
            }
            (UnknownHeader { word, suggestion }, Pt) => {
                format!("não conheço `{word}:`; seria `{suggestion}:`?")
            }
            (UnknownHeader { word, suggestion }, Es) => {
                format!("no conozco `{word}:`; ¿sería `{suggestion}:`?")
            }
            (BadPartCommand { part }, En) => format!(
                "after `{part}:` comes a dynamic (`mf`), `out` or `in`, `cresc to ff over 4 bars`, `swing 60%`, `duck by kick`, or the sound and its effects (`synth.saw -> lowpass`)"
            ),
            (BadPartCommand { part }, Pt) => format!(
                "depois de `{part}:` vem uma dinâmica (`mf`), `out` ou `in`, `cresc to ff over 4 bars`, `swing 60%`, `duck by kick`, ou o som e os efeitos (`synth.saw -> lowpass`)"
            ),
            (BadPartCommand { part }, Es) => format!(
                "después de `{part}:` va una dinámica (`mf`), `out` o `in`, `cresc to ff over 4 bars`, `swing 60%`, `duck by kick`, o el sonido y sus efectos (`synth.saw -> lowpass`)"
            ),
            (UnknownWord { word, suggestion }, En) => {
                format!("I do not know `{word}`; did you mean `{suggestion}`?")
            }
            (UnknownWord { word, suggestion }, Pt) => {
                format!("não conheço `{word}`; seria `{suggestion}`?")
            }
            (UnknownWord { word, suggestion }, Es) => {
                format!("no conozco `{word}`; ¿sería `{suggestion}`?")
            }
            (UnknownMotifForm { name, form }, En) => format!(
                "`{name}` is a motif, but `.{form}` is not one of its forms: `.inv`, `.retro`, `.ri`, `+2` (degrees), `+3st` (semitones)"
            ),
            (UnknownMotifForm { name, form }, Pt) => format!(
                "`{name}` é um motivo, mas `.{form}` não é uma forma dele: `.inv`, `.retro`, `.ri`, `+2` (graus), `+3st` (semitons)"
            ),
            (UnknownMotifForm { name, form }, Es) => format!(
                "`{name}` es un motivo, pero `.{form}` no es una de sus formas: `.inv`, `.retro`, `.ri`, `+2` (grados), `+3st` (semitonos)"
            ),
            (UnknownStroke { ch, instrument }, En) => format!("`{ch}` is not a stroke {}", instrument.help(En)),
            (UnknownStroke { ch, instrument }, Pt) => format!("`{ch}` não é um golpe {}", instrument.help(Pt)),
            (UnknownStroke { ch, instrument }, Es) => format!("`{ch}` no es un golpe {}", instrument.help(Es)),
            (BadMeterGroups { text, units }, En) => format!("`{text}` should be groups that add up to {units}, such as `2+2+3` for 7/8"),
            (BadMeterGroups { text, units }, Pt) => format!("`{text}` deveria ser grupos que somam {units}, como `2+2+3` para 7/8"),
            (BadMeterGroups { text, units }, Es) => format!("`{text}` debería ser grupos que sumen {units}, como `2+2+3` para 7/8"),
            (BadRange { from, to }, En) => format!("the range ends before it starts: write `from bar {to} to {from}`"),
            (BadRange { from, to }, Pt) => format!("o trecho termina antes de começar: escreva `from bar {to} to {from}`"),
            (BadRange { from, to }, Es) => format!("el tramo termina antes de empezar: escribe `from bar {to} to {from}`"),
            (FrameInRange, En) => "a change of tempo, meter or key holds until the next one: write it with `at bar`, and another where it should go back".into(),
            (FrameInRange, Pt) => "uma mudança de andamento, fórmula ou tom vale até a próxima: escreva com `at bar`, e outra onde ela deve voltar".into(),
            (FrameInRange, Es) => "un cambio de tempo, compás o tonalidad vale hasta el siguiente: escríbelo con `at bar`, y otro donde deba volver".into(),
            (FrameAtBeat, En) => "meter and key change at a bar line: write `at bar 9:` without `beat`".into(),
            (FrameAtBeat, Pt) => "fórmula e tom mudam na barra de compasso: escreva `at bar 9:` sem `beat`".into(),
            (FrameAtBeat, Es) => "el compás y la tonalidad cambian en la barra: escribe `at bar 9:` sin `beat`".into(),
            (BeatOutOfBar { bar, beat, beats }, En) => format!("bar {bar} has {}, so there is no beat {beat}", beats_en(*beats)),
            (BeatOutOfBar { bar, beat, beats }, Pt) => format!("o compasso {bar} tem {}, então não existe o tempo {beat}", beats_pt(*beats)),
            (BeatOutOfBar { bar, beat, beats }, Es) => format!("el compás {bar} tiene {}, así que no existe el tiempo {beat}", beats_es(*beats)),
            (LineChangeOnlyAtBar, En) => "a line can change at a bar (`at bar 9: melody = …`) outside patterns and sections, but not with `every` or inside a pattern; to vary it every few bars, use a pattern with `every`".into(),
            (LineChangeOnlyAtBar, Pt) => "uma linha pode mudar num compasso (`at bar 9: melodia = …`) fora de padrões e seções, mas não com `every` nem dentro de um padrão; para variar de tantos em tantos compassos, use um padrão com `every`".into(),
            (UnknownGroove { name, closest, names }, En) => match closest {
                Some(c) => format!("there is no groove called `{name}`; did you mean `{c}`? The grooves are: {names}"),
                None => format!("there is no groove called `{name}`; the grooves are: {names}"),
            },
            (UnknownGroove { name, closest, names }, Pt) => match closest {
                Some(c) => format!("não existe a levada `{name}`; seria `{c}`? As levadas são: {names}"),
                None => format!("não existe a levada `{name}`; as levadas são: {names}"),
            },
            (UnknownGroove { name, closest, names }, Es) => match closest {
                Some(c) => format!("no existe el ritmo `{name}`; ¿sería `{c}`? Los ritmos son: {names}"),
                None => format!("no existe el ritmo `{name}`; los ritmos son: {names}"),
            },
            (TubeAndDrive, En) => "the tube is Manguebyte's drive stage set up as a valve, so a chain has one or the other; the drive's settings win here".into(),
            (TubeAndDrive, Pt) => "a válvula é o estágio de drive do Manguebyte ajustado como válvula, então a cadeia tem um ou o outro; aqui valem os ajustes do drive".into(),
            (TubeAndDrive, Es) => "la válvula es la etapa de drive de Manguebyte ajustada como válvula, así que la cadena tiene una u otro; aquí valen los ajustes del drive".into(),
            (GrooveOnlyBare, En) => "a groove writes lines, so it goes on a line of its own, without `at bar` or `every`; to change it at a bar, write the line that changes (`at bar 9: hh = …`) or use patterns".into(),
            (GrooveOnlyBare, Pt) => "uma levada escreve linhas, então vai numa linha só dela, sem `at bar` nem `every`; para mudar num compasso, escreva a linha que muda (`at bar 9: hh = …`) ou use padrões".into(),
            (GrooveOnlyBare, Es) => "un ritmo escribe líneas, así que va en una línea propia, sin `at bar` ni `every`; para cambiarlo en un compás, escribe la línea que cambia (`at bar 9: hh = …`) o usa patrones".into(),
            (DegreeRange { degree }, En) => format!("`{degree}` is not a degree a melody reaches: degrees go from 1, the key's first note, up to 21, three octaves higher; for notes below, write a comma after the degree (`5,`)"),
            (DegreeRange { degree }, Pt) => format!("`{degree}` não é um grau que uma melodia alcança: os graus vão do 1, a primeira nota do tom, até o 21, três oitavas acima; para notas mais graves, escreva uma vírgula depois do grau (`5,`)"),
            (DegreeRange { degree }, Es) => format!("`{degree}` no es un grado que una melodía alcance: los grados van del 1, la primera nota de la tonalidad, hasta el 21, tres octavas arriba; para notas más graves, escribe una coma después del grado (`5,`)"),
            (GrooveMeter, En) => "the grooves are in 4/4, and this piece is in another meter; write `meter: 4/4`, or write the drum lines yourself".into(),
            (GrooveMeter, Pt) => "as levadas são em 4/4, e esta peça está em outra fórmula; escreva `meter: 4/4`, ou escreva as linhas da bateria você mesmo".into(),
            (GrooveMeter, Es) => "los ritmos son en 4/4, y esta pieza está en otro compás; escribe `meter: 4/4`, o escribe tú las líneas de la batería".into(),
            (LineChangeOnlyAtBar, Es) => "una línea puede cambiar en un compás (`at bar 9: melodia = …`) fuera de patrones y secciones, pero no con `every` ni dentro de un patrón; para variarla cada tantos compases, usa un patrón con `every`".into(),
            (UnknownListPick { name, pick }, En) => format!(
                "the list `{name}` has no `.{pick}`: pick `.1`, `.2`…, `.all` or `.random`"
            ),
            (UnknownListPick { name, pick }, Pt) => format!(
                "a lista `{name}` não tem `.{pick}`: escolha `.1`, `.2`…, `.all` ou `.random`"
            ),
            (UnknownListPick { name, pick }, Es) => format!(
                "la lista `{name}` no tiene `.{pick}`: elige `.1`, `.2`…, `.all` o `.random`"
            ),
            (BadUnit { unit, name }, En) => format!("`{name}` is not measured in {unit}"),
            (BadUnit { unit, name }, Pt) => format!("`{name}` não se mede em {unit}"),
            (
                ParamOutOfRange {
                    name,
                    value,
                    min,
                    max,
                },
                En,
            ) => {
                format!("{value} is outside the range of `{name}`, {min} to {max}")
            }
            (
                ParamOutOfRange {
                    name,
                    value,
                    min,
                    max,
                },
                Pt,
            ) => {
                format!("{value} está fora da faixa de `{name}`, de {min} a {max}")
            }
            (HairpinWithoutTarget { line }, En) => format!(
                "the hairpin in `{line}` has no dynamic mark after it to arrive at, so it moves one step"
            ),
            (HairpinWithoutTarget { line }, Pt) => format!(
                "o crescendo ou diminuendo de `{line}` não tem dinâmica depois para chegar, então anda um degrau"
            ),
            (DuplicateLine { name }, En) => {
                format!("`{name}` is written twice; the last one counts")
            }
            (DuplicateLine { name }, Pt) => format!("`{name}` aparece duas vezes; vale a última"),
            (SameBarChange { bar, what }, En) => {
                format!(
                    "two {} changes at bar {bar}; the last one counts",
                    what.words(En)
                )
            }
            (UnclosedBlock { name }, Es) => {
                format!("el bloque `{name}` se abre con {{ pero nunca se cierra con }}")
            }
            (StrayClose, Es) => "esta } no cierra nada".into(),
            (UnknownLine, Es) => "no entiendo esta línea".into(),
            (Expected { what, after }, Es) => {
                format!("falta {} después de `{after}`", what.words(Es))
            }
            (Unexpected { text }, Es) => format!("`{text}` no va aquí"),
            (BadMeter { text }, Es) => format!(
                "`{text}` no es una indicación de compás: escribe dos números como 4/4 o 6/8, el de abajo 1, 2, 4, 8, 16 o 32"
            ),
            (TempoOutOfRange { bpm }, Es) => {
                format!("un tempo de {bpm} está fuera de 10 a 400 pulsos por minuto")
            }
            (UnknownTuning { text }, Es) => format!(
                "`{text}` no es una afinación; escribe un temperamento (`werckmeister iii`, `mesotónica en re`, `justa`), pasos iguales (`19-edo`) o la altura del la (`la = 415 Hz`)"
            ),
            (UnknownKey { text }, Es) => {
                format!("`{text}` no es una tonalidad; escríbela como `A minor` o `F# major`")
            }
            (DuplicateHeader { name }, Es) => {
                format!("`{name}:` aparece dos veces; vale la última")
            }
            (BadPickup { beat, beats }, Es) => {
                format!("un compás de {beats} tiempos no tiene un tiempo {beat} para empezar")
            }
            (BarZero, Es) => "los compases se cuentan desde 1".into(),
            (
                MissingNumber {
                    name,
                    example,
                    every_part,
                },
                Es,
            ) => {
                let mut s = format!("falta el número después de `{name} =`");
                if let Some(e) = example {
                    s += &format!("; por ejemplo `{name} = {e}`");
                }
                if *every_part {
                    s += " (sin nombre de parte, vale para todas las partes)";
                }
                s
            }
            (EmptyLine { name }, Es) => {
                format!("la línea `{name}` está vacía: escribe la música después del `=`")
            }
            (EmptyDefinition { name, row: false }, Es) => {
                format!("el motivo `{name}` está vacío: escribe las notas después del `=`")
            }
            (EmptyDefinition { name, row: true }, Es) => {
                format!("la serie `{name}` está vacía: escribe las notas después del `=`")
            }
            (UnclosedBracket { open }, Es) => format!("este {open} nunca se cierra"),
            (UnexpectedChar { ch }, Es) => format!("`{ch}` no significa nada aquí"),
            (UnknownNote { text }, Es) => format!(
                "`{text}` no es una nota: las notas son do re mi fa sol la si, o c d e f g a b, con la octava, como do4"
            ),
            (GluedNotesInGroup { first, second }, Es) => {
                format!("hay dos notas pegadas; sepáralas con un espacio: `{first} {second}`")
            }
            (GluedNotes { first, second }, Es) => format!(
                "hay dos notas pegadas en un tiempo; escríbelas entre corchetes: `[{first} {second}]`"
            ),
            (UnknownDrum { ch }, Es) => format!(
                "`{ch}` no es un símbolo de batería: c hi-hat cerrado, o hi-hat abierto, b bombo, s caja, r ride, x crash, t tom agudo, m tom medio, f tom de piso, k aro, p palmas"
            ),
            (UnknownStrum { ch }, Es) => format!(
                "`{ch}` no es un símbolo de rasgueo: d hacia abajo, u hacia arriba, m apagado, g golpe en la tapa, t hacia abajo con golpe, - la mano pasa, _ deja sonar"
            ),
            (UnknownChord { text }, Es) => format!("no conozco el acorde `{text}`"),
            (UnknownMark { word }, Es) => format!(
                "`{word}:` no es una dinámica (ppp pp p mp mf f ff fff sfz fp) ni una señal (segno: fine: coda:)"
            ),
            (ChanceRange { percent }, Es) => {
                format!("una probabilidad de {percent}% no está entre 0% y 100%")
            }
            (DynamicBeforeNothing, Es) => "la dinámica va justo antes de una nota".into(),
            (UnknownTechnique { word, closest }, Es) => match closest {
                Some(c) => format!("no conozco la técnica `:{word}`; ¿quisiste decir `:{c}`?"),
                None => format!(
                    "no conozco la técnica `:{word}`: `:tr` trino, `:mord` y `:mordi` mordentes, `:arp` acorde arpegiado"
                ),
            },
            (OrnamentNeedsNote { word }, Es) => format!(
                "`:{word}` va después de una nota: toca su vecina en la tonalidad, y un tambor o un rasgueo no tiene vecina"
            ),
            (GraceBeforeNothing, Es) => {
                "la nota de adorno, escrita con acento grave (`), va justo antes de la nota en la que cae".into()
            }
            (EmptyBrackets, Es) => "estos corchetes están vacíos".into(),
            (EmptyChoice, Es) => "una de las opciones entre { } está vacía".into(),
            (MisplacedMarker { marker }, Es) => {
                format!("`{marker}:` va al principio de un compás")
            }
            (MisplacedJump { jump }, Es) => {
                format!("`{jump}` va al final de un compás, justo antes de la barra")
            }
            (MisplacedRepeatCount, Es) => {
                "el número de veces, como `x4`, va justo después de :|".into()
            }
            (EmptyBar, Es) => "este compás está vacío; escribe silencios, como `- - - -`".into(),
            (BarRepeatNotAlone, Es) => {
                "`%` vale un compás entero y va solo entre las barras".into()
            }
            (NothingToRepeat, Es) => "no hay un compás antes de este `%` para repetir".into(),
            (HoldWithNothing, Es) => "este `_` no tiene una nota antes para sostener".into(),
            (NoOctave { note }, Es) => format!(
                "`{note}` no tiene octava y ninguna nota anterior le da una, así que vale {note}4"
            ),
            (
                BeatCount {
                    line,
                    bar,
                    found,
                    expected: _,
                    meter,
                },
                Es,
            ) => format!(
                "el compás {bar} de `{line}` tiene {}, pero la indicación de compás es {meter}",
                beats_es(*found)
            ),
            (
                PickupBeats {
                    line,
                    found,
                    expected,
                },
                Es,
            ) => format!(
                "la anacrusa de `{line}` tiene {}, pero el pickup deja lugar para {}",
                beats_es(*found),
                beats_es(*expected)
            ),
            (
                ChordsOffBeat {
                    line,
                    bar,
                    chords,
                    beats,
                },
                Es,
            ) => format!(
                "el compás {bar} de `{line}` reparte {} entre {chords} acordes, y eso no cae en los tiempos; usa _ para decir cuánto dura cada uno, como `Am _ F _`",
                beats_es(*beats)
            ),
            (
                JumpWithoutMarker {
                    line,
                    jump,
                    bar,
                    marker,
                },
                Es,
            ) => format!(
                "hay un {jump} en el compás {bar} de `{line}`, pero ningún {marker} para él"
            ),
            (RepeatsNeverEnd { line }, Es) => {
                format!("las repeticiones y saltos de `{line}` nunca terminan")
            }
            (StrumWithoutChords { part }, Es) => format!(
                "el rasgueo de `{part}` no tiene acordes para tocar; agrega una línea `chords = | Am | F |`"
            ),
            (UnknownPattern { name }, Es) => format!("no existe un patrón llamado `{name}`"),
            (UnknownTarget { name }, Es) => {
                format!("no existe una parte, línea o patrón llamado `{name}`")
            }
            (LineNotPart { line, part }, Es) => format!(
                "`{line}` es una línea de la parte `{part}`; out, in y los matices valen para la parte entera: `{part}:`"
            ),
            (UnknownSection { name }, Es) => format!("no existe una sección llamada `{name}`"),
            (MotifLoop { name }, Es) => format!("el motivo `{name}` se usa a sí mismo y nunca terminaría"),
            (BracesOneOption { inner }, Es) => format!("las llaves eligen entre opciones separadas por `|`, como `{{a|b}}`; para agrupar notas en un tiempo, usa corchetes: `[{inner}]` (y `[{inner}]x4` para repetirlo)"),
            (MotifWithBars, Es) => "un motivo es un trozo de tiempos, sin barras de compás; para compases enteros, usa una lista".into(),
            (UnknownRow { name }, Es) => format!("no existe una serie, un motivo o un vector de notas llamado `{name}`"),
            (BadRowForm { form }, Es) => format!("`{form}` no es una forma de serie: usa P, I, R o RI con un número de 0 a 11, como en serie.RI3"),
            (BadRowNote { text }, Es) => format!("`{text}` no es una nota de serie: usa 0 a 11 o un nombre de nota, como do, mib4 o c"),
            (RowRepeats { note }, Es) => format!("esta serie de doce notas repite `{note}`; una serie dodecafónica usa cada una de las doce notas una vez"),
            (ListIndex { name, index, count }, Es) => format!("la lista `{name}` tiene {count} melodías, así que no existe la número {index}"),
            (NoPlaceholders, Es) => "esta línea toma notas de una serie, pero no tiene ningún `o` donde ponerlas".into(),
            (UnknownSound { name, closest }, Es) => match closest {
                Some(c) => format!(
                    "no existe un sonido o efecto llamado `{name}`; ¿quisiste decir `{c}`? El panel Sonidos los muestra todos"
                ),
                None => format!(
                    "no existe un sonido o efecto llamado `{name}`; el panel Sonidos los muestra todos"
                ),
            },
            (UnknownParam { name, closest }, Es) => match closest {
                Some(c) => format!("no conozco el parámetro `{name}`; ¿sería `{c}`?"),
                None => format!("todavía no conozco el parámetro `{name}`, así que no tiene perilla"),
            },
            (BadUnit { unit, name }, Es) => format!("`{name}` no se mide en {unit}"),
            (
                ParamOutOfRange {
                    name,
                    value,
                    min,
                    max,
                },
                Es,
            ) => format!("{value} está fuera del rango de `{name}`, de {min} a {max}"),
            (HairpinWithoutTarget { line }, Es) => format!(
                "el regulador de `{line}` no tiene una dinámica después a la que llegar, así que avanza un escalón"
            ),
            (DuplicateLine { name }, Es) => format!("`{name}` aparece dos veces; vale la última"),
            (SameBarChange { bar, what }, Es) => format!(
                "dos cambios de {} en el compás {bar}; vale el último",
                what.words(Es)
            ),
            (SameBarChange { bar, what }, Pt) => {
                format!(
                    "duas mudanças de {} no compasso {bar}; vale a última",
                    what.words(Pt)
                )
            }
            (BadEuclidForm { text }, En) => format!(
                "`{text}`: write a Euclidean rhythm as the symbol and two numbers, the hits and the steps, such as `b(3,8)`, and maybe a third that turns it, `b(3,8,2)`"
            ),
            (BadEuclidForm { text }, Pt) => format!(
                "`{text}`: escreva um ritmo euclidiano como o símbolo e dois números, os toques e os passos, como `b(3,8)`, e talvez um terceiro que gira o ritmo, `b(3,8,2)`"
            ),
            (BadEuclidForm { text }, Es) => format!(
                "`{text}`: escribe un ritmo euclidiano como el símbolo y dos números, los golpes y los pasos, como `b(3,8)`, y quizá un tercero que lo gira, `b(3,8,2)`"
            ),
            (BadEuclid { steps, .. }, En) if *steps < 1 || *steps > 64 => {
                format!("a Euclidean rhythm takes from 1 to 64 steps, not {steps}")
            }
            (BadEuclid { steps, .. }, Pt) if *steps < 1 || *steps > 64 => {
                format!("um ritmo euclidiano tem de 1 a 64 passos, não {steps}")
            }
            (BadEuclid { steps, .. }, Es) if *steps < 1 || *steps > 64 => {
                format!("un ritmo euclidiano tiene de 1 a 64 pasos, no {steps}")
            }
            (BadEuclid { hits, steps }, En) => {
                format!("{hits} hits do not fit in {steps} steps: the first number is the hits, the second the steps")
            }
            (BadEuclid { hits, steps }, Pt) => {
                format!("{hits} toques não cabem em {steps} passos: o primeiro número são os toques, o segundo os passos")
            }
            (BadEuclid { hits, steps }, Es) => {
                format!("{hits} golpes no caben en {steps} pasos: el primer número son los golpes, el segundo los pasos")
            }
            (ArpOctaves { count }, En) => {
                format!("an arpeggiator goes over 1 to 4 octaves, not {count}")
            }
            (ArpOctaves { count }, Pt) => {
                format!("um arpejador percorre de 1 a 4 oitavas, não {count}")
            }
            (ArpOctaves { count }, Es) => {
                format!("un arpegiador recorre de 1 a 4 octavas, no {count}")
            }
            (ArpWithoutChords { part }, En) => format!(
                "the arpeggiator of `{part}` has no chords to play; add a line `chords = | Am | F |`"
            ),
            (ArpWithoutChords { part }, Pt) => format!(
                "o arpejador de `{part}` não tem acordes para tocar; acrescente uma linha `chords = | Am | F |`"
            ),
            (ArpWithoutChords { part }, Es) => format!(
                "el arpegiador de `{part}` no tiene acordes que tocar; añade una línea `chords = | Am | F |`"
            ),
            (DuckAmount { amount }, En) => format!(
                "a part ducks by 0% to 100% (or 0 to 1) of its volume, not {}",
                amount_text(*amount)
            ),
            (DuckAmount { amount }, Pt) => format!(
                "uma parte abaixa de 0% a 100% (ou de 0 a 1) do seu volume, não {}",
                amount_text(*amount)
            ),
            (DuckAmount { amount }, Es) => format!(
                "una parte baja de 0% a 100% (o de 0 a 1) de su volumen, no {}",
                amount_text(*amount)
            ),
            (BadSpeed { verb, times }, En) => format!(
                "`{verb}` takes a whole number from 1 to 16, so every bar lands on a bar line: `{verb} 2`, not `{verb} {times}`"
            ),
            (BadSpeed { verb, times }, Pt) => format!(
                "`{verb}` leva um número inteiro de 1 a 16, para todo compasso cair numa barra: `{verb} 2`, não `{verb} {times}`"
            ),
            (BadSpeed { verb, times }, Es) => format!(
                "`{verb}` lleva un número entero de 1 a 16, para que cada compás caiga en una barra: `{verb} 2`, no `{verb} {times}`"
            ),
            (DuplicateGroup { name, section: false }, En) => format!("there are two patterns called `{name}`; give the second another name, or put its lines in the first"),
            (DuplicateGroup { name, section: false }, Pt) => format!("há dois padrões chamados `{name}`; dê outro nome ao segundo, ou ponha as linhas dele no primeiro"),
            (DuplicateGroup { name, section: false }, Es) => format!("hay dos patrones llamados `{name}`; dale otro nombre al segundo, o pon sus líneas en el primero"),
            (DuplicateGroup { name, section: true }, En) => format!("there are two sections called `{name}`; give the second another name, or put its lines in the first"),
            (DuplicateGroup { name, section: true }, Pt) => format!("há duas seções chamadas `{name}`; dê outro nome à segunda, ou ponha as linhas dela na primeira"),
            (DuplicateGroup { name, section: true }, Es) => format!("hay dos secciones llamadas `{name}`; dale otro nombre a la segunda, o pon sus líneas en la primera"),
            (DefinitionLikeANote { name, what }, En) => format!("`{name}` is a note, so {} cannot have that name: wherever it was used, the note would stop playing; choose another name, such as `{name}_riff`", defined_en(*what)),
            (DefinitionLikeANote { name, what }, Pt) => format!("`{name}` é uma nota, então {} não pode ter esse nome: onde ele fosse usado, a nota deixaria de tocar; escolha outro nome, como `{name}_riff`", defined_pt(*what)),
            (DefinitionLikeANote { name, what }, Es) => format!("`{name}` es una nota, así que {} no puede llamarse así: donde se usara, la nota dejaría de sonar; elige otro nombre, como `{name}_riff`", defined_es(*what)),
            (NotWhole { verb, value }, En) => format!("`{verb}` moves by whole steps, and `{value}` is not whole: write `{verb} {}` or `{verb} {}`", value.trunc(), value.trunc() + value.signum()),
            (NotWhole { verb, value }, Pt) => format!("`{verb}` anda em passos inteiros, e `{}` não é inteiro: escreva `{verb} {}` ou `{verb} {}`", comma(*value), value.trunc(), value.trunc() + value.signum()),
            (NotWhole { verb, value }, Es) => format!("`{verb}` avanza en pasos enteros, y `{}` no es entero: escribe `{verb} {}` o `{verb} {}`", comma(*value), value.trunc(), value.trunc() + value.signum()),
            (DensityFraction { value }, En) => format!("`density {value}` would keep {value}% of the hits, almost none; for a share, write a percentage, such as `density {}%`", value * 100.0),
            (DensityFraction { value }, Pt) => format!("`density {}` deixaria só {}% das batidas, quase nenhuma; para uma parte delas, escreva a porcentagem, como `density {}%`", comma(*value), comma(*value), comma(value * 100.0)),
            (DensityFraction { value }, Es) => format!("`density {}` dejaría solo el {}% de los golpes, casi ninguno; para una parte de ellos, escribe el porcentaje, como `density {}%`", comma(*value), comma(*value), comma(value * 100.0)),
            (ListMelodyInBeat { name, pick, random: true }, En) => format!("`{name}.{pick}` draws a whole melody each time round, so it takes the whole line: `melody = {name}.{pick}`; to mix a melody with other bars, pick it by its number, `| {name}.2 |`"),
            (ListMelodyInBeat { name, pick, random: true }, Pt) => format!("`{name}.{pick}` sorteia uma melodia inteira a cada volta, então ocupa a linha toda: `melodia = {name}.{pick}`; para misturar uma melodia com outros compassos, escolha-a pelo número, `| {name}.2 |`"),
            (ListMelodyInBeat { name, pick, random: true }, Es) => format!("`{name}.{pick}` sortea una melodía entera cada vuelta, así que ocupa toda la línea: `melodia = {name}.{pick}`; para mezclar una melodía con otros compases, elígela por su número, `| {name}.2 |`"),
            (ListMelodyInBeat { name, pick, random: false }, En) => format!("`{name}.{pick}` puts in whole melodies, bars and all, so it stands alone between bar lines: `| {name}.{pick} |`"),
            (ListMelodyInBeat { name, pick, random: false }, Pt) => format!("`{name}.{pick}` põe melodias inteiras, com os seus compassos, então fica sozinho entre as barras: `| {name}.{pick} |`"),
            (ListMelodyInBeat { name, pick, random: false }, Es) => format!("`{name}.{pick}` pone melodías enteras, con sus compases, así que va solo entre las barras: `| {name}.{pick} |`"),
            (EveryOnce, En) => "`every` already plays it once each time; for one time only, write the bar: `at bar 8: play fill once`".into(),
            (EveryOnce, Pt) => "`a cada` já toca uma vez em cada grupo de compassos; para uma vez só, diga o compasso: `no compasso 8: toque fill uma vez`".into(),
            (EveryOnce, Es) => "`cada` ya lo toca una vez en cada grupo de compases; para una sola vez, di el compás: `en el compás 8: toca fill una vez`".into(),
            (TooBig { text }, Pt) => format!("o número {}ficou grande demais para o Aratu guardar exato; use números menores", if text.is_empty() { String::new() } else { format!("`{text}` ") }),
            (TooBig { text }, Es) => format!("el número {}quedó demasiado grande para que Aratu lo guarde exacto; usa números más pequeños", if text.is_empty() { String::new() } else { format!("`{text}` ") }),
            (TooBig { text }, En) => format!("the number {}is too big for Aratu to keep exactly; use smaller numbers", if text.is_empty() { String::new() } else { format!("`{text}` ") }),
            (NoteWithoutOctave { note }, Pt) => format!("num valor, a nota precisa da oitava: `{note}4`, não `{note}`"),
            (NoteWithoutOctave { note }, Es) => format!("en un valor, la nota necesita su octava: `{note}4`, no `{note}`"),
            (NoteWithoutOctave { note }, En) => format!("in a value, a note needs its octave: `{note}4`, not `{note}`"),
            (ValueCycle { names }, Pt) => format!("um valor não pode depender de si mesmo: {names}"),
            (ValueCycle { names }, Es) => format!("un valor no puede depender de sí mismo: {names}"),
            (ValueCycle { names }, En) => format!("a value cannot depend on itself: {names}"),
            (UnknownValue { name, closest }, Pt) => format!("não conheço o valor `{name}`; um valor se cria com `seja {name} = …`{}", maybe_pt(closest)),
            (UnknownValue { name, closest }, Es) => format!("no conozco el valor `{name}`; un valor se crea con `sea {name} = …`{}", maybe_es(closest)),
            (UnknownValue { name, closest }, En) => format!("I do not know the value `{name}`; a value is made with `let {name} = …`{}", maybe_en(closest)),
            (SectionNotYet, Pt) => "`seção` só serve para comparar com o nome de uma seção: `se seção == refrão:`".into(),
            (SectionNotYet, Es) => "`sección` solo sirve para comparar con el nombre de una sección: `si sección == estribillo:`".into(),
            (SectionNotYet, En) => "`section` is only for comparing with a section's name: `if section == chorus:`".into(),
            (KindsMixed { op, left, right }, Pt) => format!("não dá para {} {} e {}: {}", op_pt(*op), kind(*left, Pt), kind(*right, Pt), mixed_hint(*op, Pt)),
            (KindsMixed { op, left, right }, Es) => format!("no se puede {} {} y {}: {}", op_es(*op), kind(*left, Es), kind(*right, Es), mixed_hint(*op, Es)),
            (KindsMixed { op, left, right }, En) => format!("{} {} and {} does not work: {}", op_en(*op), kind(*left, En), kind(*right, En), mixed_hint(*op, En)),
            (NoteNegative, Pt) => "uma nota não leva sinal de menos; para descer, tire graus (`raiz - 2`) ou semitons (`raiz - 2 st`)".into(),
            (NoteNegative, Es) => "una nota no lleva signo menos; para bajar, resta grados (`raíz - 2`) o semitonos (`raíz - 2 st`)".into(),
            (NoteNegative, En) => "a note takes no minus sign; to move it down, take away degrees (`root - 2`) or semitones (`root - 2 st`)".into(),
            (UnitAfter { got }, Pt) => format!("uma unidade (`tempos`, `Hz`, `st`, `%`) vai depois de um número, e aqui vem {}", kind(*got, Pt)),
            (UnitAfter { got }, Es) => format!("una unidad (`tiempos`, `Hz`, `st`, `%`) va después de un número, y aquí viene {}", kind(*got, Es)),
            (UnitAfter { got }, En) => format!("a unit (`beats`, `Hz`, `st`, `%`) goes after a number, and this is {}", kind(*got, En)),
            (NoteFraction, Pt) => "uma nota sobe um número inteiro de graus ou de semitons: `+1` ou `+2`, não `+1,5`".into(),
            (NoteFraction, Es) => "una nota sube un número entero de grados o de semitonos: `+1` o `+2`, no `+1,5`".into(),
            (NoteFraction, En) => "a note moves a whole number of degrees or semitones: `+1` or `+2`, not `+1.5`".into(),
            (NotesAdded, Pt) => "somar duas notas não dá uma nota; para tocá-las juntas, escreva na música: `dó4+mi4`".into(),
            (NotesAdded, Es) => "sumar dos notas no da una nota; para tocarlas juntas, escríbelas en la música: `do4+mi4`".into(),
            (NotesAdded, En) => "adding two notes does not give a note; to play them together, write them in the music: `c4+e4`".into(),
            (UnitsDiffer { left, right }, Pt) => format!("`{}` e `{}` são medidas diferentes e não se somam; use uma unidade só, como `1 tempo + 2 tempos`", crate::expr::say(*left, Pt), crate::expr::say(*right, Pt)),
            (UnitsDiffer { left, right }, Es) => format!("`{}` y `{}` son medidas distintas y no se suman; usa una sola unidad, como `1 tiempo + 2 tiempos`", crate::expr::say(*left, Es), crate::expr::say(*right, Es)),
            (UnitsDiffer { left, right }, En) => format!("`{}` and `{}` are different measures and do not add up; use one unit, such as `1 beat + 2 beats`", crate::expr::say(*left, En), crate::expr::say(*right, En)),
            (MissingUnit { with }, Pt) => format!("um lado é {} e o outro é um número sem unidade: escreva a unidade dos dois lados, como `1 tempo + 2 tempos`", kind(*with, Pt)),
            (MissingUnit { with }, Es) => format!("un lado es {} y el otro un número sin unidad: escribe la unidad en los dos lados, como `1 tiempo + 2 tiempos`", kind(*with, Es)),
            (MissingUnit { with }, En) => format!("one side is {} and the other a number with no unit: write the unit on both sides, such as `1 beat + 2 beats`", kind(*with, En)),
            (NoteTimes, Pt) => "não dá para multiplicar ou dividir uma nota; para subir, some graus (`dó4 + 2`) ou semitons (`dó4 + 2 st`)".into(),
            (NoteTimes, Es) => "no se puede multiplicar ni dividir una nota; para subir, suma grados (`do4 + 2`) o semitonos (`do4 + 2 st`)".into(),
            (NoteTimes, En) => "a note cannot be multiplied or divided; to move it up, add degrees (`c4 + 2`) or semitones (`c4 + 2 st`)".into(),
            (DivideByZero, Pt) => "divisão por zero".into(),
            (DivideByZero, Es) => "división por cero".into(),
            (DivideByZero, En) => "division by zero".into(),
            (BadMod, Pt) => "`mod` precisa de um número inteiro maior que zero depois dele, como `mod 4`".into(),
            (BadMod, Es) => "`mod` necesita un número entero mayor que cero después, como `mod 4`".into(),
            (BadMod, En) => "`mod` needs a whole number above zero after it, such as `mod 4`".into(),
            (LetNoName, Pt) => "falta o nome do valor depois de `seja`: `seja raiz = lá2`".into(),
            (LetNoName, Es) => "falta el nombre del valor después de `sea`: `sea raíz = la2`".into(),
            (LetNoName, En) => "the value's name is missing after `let`: `let root = a2`".into(),
            (LetNoEquals { name }, Pt) => format!("falta `=` depois de `seja {name}`: `seja {name} = lá2`"),
            (LetNoEquals { name }, Es) => format!("falta `=` después de `sea {name}`: `sea {name} = la2`"),
            (LetNoEquals { name }, En) => format!("`=` is missing after `let {name}`: `let {name} = a2`"),
            (LetEmpty { name }, Pt) => format!("falta o valor depois de `seja {name} =`: um número, uma nota (`lá2`) ou uma duração (`2 tempos`)"),
            (LetEmpty { name }, Es) => format!("falta el valor después de `sea {name} =`: un número, una nota (`la2`) o una duración (`2 tiempos`)"),
            (LetEmpty { name }, En) => format!("the value is missing after `let {name} =`: a number, a note (`a2`) or a length (`2 beats`)"),
            (ValueLikeANote { name }, Pt) => format!("`{name}` já é uma nota; escolha outro nome para o valor, como `alvo` ou `nota_{name}`"),
            (ValueLikeANote { name }, Es) => format!("`{name}` ya es una nota; elige otro nombre para el valor, como `meta` o `nota_{name}`"),
            (ValueLikeANote { name }, En) => format!("`{name}` is a note already; choose another name for the value, such as `target` or `note_{name}`"),
            (ValueLikeAKeyword { name }, Pt) => format!("`{name}` é uma palavra do Aratu; escolha outro nome para o valor"),
            (ValueLikeAKeyword { name }, Es) => format!("`{name}` es una palabra de Aratu; elige otro nombre para el valor"),
            (ValueLikeAKeyword { name }, En) => format!("`{name}` is one of Aratu's words; choose another name for the value"),
            (ValueNameUsed { name, by }, Pt) => format!("`{name}` já é o nome de {}; escolha outro nome para o valor", used_pt(*by)),
            (ValueNameUsed { name, by }, Es) => format!("`{name}` ya es el nombre de {}; elige otro nombre para el valor", used_es(*by)),
            (ValueNameUsed { name, by }, En) => format!("`{name}` already names {}; choose another name for the value", used_en(*by)),
            (ValueTwice { name }, Pt) => format!("`{name}` tem dois valores; um nome guarda um valor só"),
            (ValueTwice { name }, Es) => format!("`{name}` tiene dos valores; un nombre guarda un solo valor"),
            (ValueTwice { name }, En) => format!("`{name}` has two values; a name holds one value"),
            (FixedNeeded { builtin }, Pt) => format!("aqui o número precisa ser fixo, e `{builtin}` muda enquanto a música toca; ele vale numa nota do compasso ou num parâmetro"),
            (FixedNeeded { builtin }, Es) => format!("aquí el número tiene que ser fijo, y `{builtin}` cambia mientras suena la música; sirve en una nota del compás o en un parámetro"),
            (FixedNeeded { builtin }, En) => format!("the number here must be fixed, and `{builtin}` changes as the music plays; it works in a note of a bar or in a parameter"),
            (LoopWithoutRound, Pt) => "`volta` conta as voltas de uma linha, de um padrão ou de uma seção, e aqui não há nenhum; para contar compassos, use `compasso`".into(),
            (LoopWithoutRound, Es) => "`vuelta` cuenta las vueltas de una línea, de un patrón o de una sección, y aquí no hay ninguno; para contar compases, usa `compás`".into(),
            (LoopWithoutRound, En) => "`loop` counts the rounds of a line, a pattern or a section, and there is none here; to count bars, use `bar`".into(),
            (BeatOutsideBar, Pt) => "`tempo` numa conta é o tempo do compasso onde a nota cai, então só vale dentro de um compasso; o andamento é `tempo: 120`".into(),
            (BeatOutsideBar, Es) => "`tiempo` en una cuenta es el tiempo del compás donde cae la nota, así que solo vale dentro de un compás; el pulso es `tempo: 120`".into(),
            (BeatOutsideBar, En) => "`beat` is the beat of the bar where the note falls, so it works only inside a bar; the tempo is `tempo: 120`".into(),
            (LetWithTime, Pt) => "um valor não muda com o tempo; para mudar a música no compasso 9, escreva a mudança: `no compasso 9: baixo.volume = 0.5`".into(),
            (LetWithTime, Es) => "un valor no cambia con el tiempo; para cambiar la música en el compás 9, escribe el cambio: `en el compás 9: bajo.volume = 0.5`".into(),
            (LetWithTime, En) => "a value does not change with time; to change the music at bar 9, write the change: `at bar 9: bass.volume = 0.5`".into(),
            (LetDotted { path }, Pt) => format!("nomes com ponto são parâmetros; escreva sem `seja`: `{path} = …`"),
            (LetDotted { path }, Es) => format!("los nombres con punto son parámetros; escribe sin `sea`: `{path} = …`"),
            (LetDotted { path }, En) => format!("dotted names are parameters; write it without `let`: `{path} = …`"),
            (LineFromValue { line, value }, Pt) => format!("uma linha precisa de compassos: `{line} = | {value} _ _ _ |`"),
            (LineFromValue { line, value }, Es) => format!("una línea necesita compases: `{line} = | {value} _ _ _ |`"),
            (LineFromValue { line, value }, En) => format!("a line needs bars: `{line} = | {value} _ _ _ |`"),
            (PlayValue { name }, Pt) => format!("`{name}` é um valor, não um padrão; `toque` precisa de um padrão"),
            (PlayValue { name }, Es) => format!("`{name}` es un valor, no un patrón; `toca` necesita un patrón"),
            (PlayValue { name }, En) => format!("`{name}` is a value, not a pattern; `play` needs a pattern"),
            (ParamInExpression { path }, Pt) => format!("ainda não dá para ler um parâmetro numa conta (`{path}`), porque ele pode estar se movendo; guarde o número num valor: `seja forca = 1`"),
            (ParamInExpression { path }, Es) => format!("todavía no se puede leer un parámetro en una cuenta (`{path}`), porque puede estar moviéndose; guarda el número en un valor: `sea fuerza = 1`"),
            (ParamInExpression { path }, En) => format!("a parameter cannot be read in a sum yet (`{path}`), since it may be moving; keep the number in a value: `let level = 1`"),
            (NoteOffKeyboard { bar }, Pt) => format!("no compasso {bar}, esta conta passa do teclado (de dó-1 a sol9), e essa nota não toca"),
            (NoteOffKeyboard { bar }, Es) => format!("en el compás {bar}, esta cuenta se sale del teclado (de do-1 a sol9), y esa nota no suena"),
            (NoteOffKeyboard { bar }, En) => format!("at bar {bar}, this sum goes off the keyboard (C-1 to G9), and that note does not play"),
            (ParamNotValue { name }, Pt) => format!("`{name} = …` define um parâmetro de todas as partes; para um valor, escreva `seja {name} = …`"),
            (ParamNotValue { name }, Es) => format!("`{name} = …` define un parámetro de todas las partes; para un valor, escribe `sea {name} = …`"),
            (ParamNotValue { name }, En) => format!("`{name} = …` sets a parameter of every part; for a value, write `let {name} = …`"),
            (TransposeUnit { steps }, Pt) => format!("`.transpose {}` move {} semitons; escreva `{} st` para deixar claro (sem `st`, `{}` são graus)", signed(*steps), steps.abs(), signed(*steps), signed(*steps)),
            (TransposeUnit { steps }, Es) => format!("`.transpose {}` mueve {} semitonos; escribe `{} st` para que quede claro (sin `st`, `{}` son grados)", signed(*steps), steps.abs(), signed(*steps), signed(*steps)),
            (TransposeUnit { steps }, En) => format!("`.transpose {}` moves {} semitones; write `{} st` to make it clear (without `st`, `{}` is degrees)", signed(*steps), steps.abs(), signed(*steps), signed(*steps)),
            (SpacedRepeat { text }, Pt) => format!("o `x` da repetição vai colado: `{}`; separado, ele vira outro tempo", text.replace(' ', "")),
            (SpacedRepeat { text }, Es) => format!("la `x` de la repetición va pegada: `{}`; separada, es otro tiempo", text.replace(' ', "")),
            (SpacedRepeat { text }, En) => format!("the `x` of a repeat goes glued on: `{}`; apart, it is another beat", text.replace(' ', "")),
            (ArityMismatch { name, want, got }, Pt) => format!("`{name}` leva {} e recebeu {}: escreva {}", count_pt(*want, "valor", "valores"), count_pt(*got, "valor", "valores"), call_shape(name, *want)),
            (ArityMismatch { name, want, got }, Es) => format!("`{name}` lleva {} y recibió {}: escribe {}", count_es(*want), count_es(*got), call_shape(name, *want)),
            (ArityMismatch { name, want, got }, En) => format!("`{name}` takes {} and was given {}: write {}", count_en(*want), count_en(*got), call_shape(name, *want)),
            (LateShiftLast, Pt) => "um movimento que lê a música (`+volta`, `+compasso`, `+tempo`) vem por último: `riff.inv+volta`".into(),
            (LateShiftLast, Es) => "un movimiento que lee la música (`+vuelta`, `+compás`, `+tiempo`) va al final: `riff.inv+vuelta`".into(),
            (LateShiftLast, En) => "a move that reads the music (`+loop`, `+bar`, `+beat`) goes last: `riff.inv+loop`".into(),
            (MotifCycle { names }, Pt) => format!("um motivo não pode usar a si mesmo, nem por outros: {names}"),
            (MotifCycle { names }, Es) => format!("un motivo no puede usarse a sí mismo, ni a través de otros: {names}"),
            (MotifCycle { names }, En) => format!("a motif cannot use itself, not even through others: {names}"),
            (BadParam { name }, Pt) => format!("`{name}` não serve de parâmetro: o nome não pode ser uma nota, uma palavra do Aratu, um valor nem repetir outro parâmetro"),
            (BadParam { name }, Es) => format!("`{name}` no sirve de parámetro: el nombre no puede ser una nota, una palabra de Aratu, un valor ni repetir otro parámetro"),
            (BadParam { name }, En) => format!("`{name}` cannot be a parameter: the name may not be a note, one of Aratu's words, a value or another parameter's"),
            (EveryBeatsMotion, Pt) => "`a cada N tempos` serve para um parâmetro que se move (`a cada 2 tempos: pad.lowpass.cutoff = 300 Hz -> 3000 Hz em 1 tempo`); padrões e mudanças contam compassos: `a cada 4 compassos`".into(),
            (EveryBeatsMotion, Es) => "`cada N tiempos` sirve para un parámetro que se mueve (`cada 2 tiempos: pad.lowpass.cutoff = 300 Hz -> 3000 Hz en 1 tiempo`); los patrones y los cambios cuentan compases: `cada 4 compases`".into(),
            (EveryBeatsMotion, En) => "`every N beats` is for a parameter that moves (`every 2 beats: pad.lowpass.cutoff = 300 Hz -> 3000 Hz over 1 beat`); patterns and changes count bars: `every 4 bars`".into(),
            (EveryBeatsTooShort { beats }, Pt) => format!("o movimento precisa caber nos {beats} tempos, em tempos, colcheias ou semicolcheias, para começar de novo a cada {beats}"),
            (EveryBeatsTooShort { beats }, Es) => format!("el movimiento tiene que caber en los {beats} tiempos, en tiempos, corcheas o semicorcheas, para empezar de nuevo cada {beats}"),
            (EveryBeatsTooShort { beats }, En) => format!("the motion must fit in the {beats} beats, in beats, eighths or sixteenths, to start again every {beats}"),
            (LoopShape, Pt) => "um laço se escreve `para i de 1 a 4:` ou `para cada nota em [dó4 mi4 sol4]:`, e depois o que ele repete".into(),
            (LoopShape, Es) => "un bucle se escribe `para i de 1 a 4:` o `para cada nota en [do4 mi4 sol4]:`, y después lo que repite".into(),
            (LoopShape, En) => "a loop is written `for i in 1 to 4:` or `for each note in [c4 e4 g4]:`, and then what it repeats".into(),
            (LoopTooLong { most }, Pt) => format!("um laço aqui dá no máximo {most} voltas, para a peça nunca travar; use números menores"),
            (LoopTooLong { most }, Es) => format!("un bucle aquí da como mucho {most} vueltas, para que la pieza nunca se trabe; usa números más pequeños"),
            (LoopTooLong { most }, En) => format!("a loop here goes round {most} times at most, so the piece never hangs; use smaller numbers"),
            (LoopsTooLong { most }, Pt) => format!("os laços desta peça, juntos, passam de {most} voltas; para a peça nunca travar, use menos voltas"),
            (LoopsTooLong { most }, Es) => format!("los bucles de esta pieza, juntos, pasan de {most} vueltas; para que la pieza nunca se trabe, usa menos vueltas"),
            (LoopsTooLong { most }, En) => format!("this piece's loops together go round more than {most} times; so the piece never hangs, use fewer rounds"),
            (LetInLoop, Pt) => "um valor tem um valor só, então `seja` não vai dentro de um laço; escreva-o antes do laço, ou use o nome do laço".into(),
            (LetInLoop, Es) => "un valor tiene un solo valor, así que `sea` no va dentro de un bucle; escríbelo antes del bucle, o usa el nombre del bucle".into(),
            (LetInLoop, En) => "a value holds one value, so `let` does not go inside a loop; write it before the loop, or use the loop's name".into(),
            (LoopEmpty, Pt) => "falta o que o laço repete, depois de `:`: `para i de 1 a 4: no compasso i * 4: toque virada`".into(),
            (LoopEmpty, Es) => "falta lo que el bucle repite, después de `:`: `para i de 1 a 4: en el compás i * 4: toca redoble`".into(),
            (LoopEmpty, En) => "what the loop repeats is missing after `:`: `for i in 1 to 4: at bar i * 4: play fill`".into(),
            (LevadaLine, Pt) => "`levada` é uma levada pronta (`levada samba`); para uma linha de batidas, escreva `batida = d u`".into(),
            (LevadaLine, Es) => "`levada` es un ritmo listo (`levada samba`); para una línea de rasgueos, escribe `rasgueo = d u` (o `batida = d u`)".into(),
            (LevadaLine, En) => "`levada` is a ready-made groove (`levada samba`); for a line of strums, write `strum = d u` (or `batida = d u`)".into(),
            (ChancePercent, Pt) => "`acaso` leva uma porcentagem de 0% a 100%: `acaso 50%`".into(),
            (ChancePercent, Es) => "`azar` lleva un porcentaje de 0% a 100%: `azar 50%`".into(),
            (ChancePercent, En) => "`chance` takes a percentage from 0% to 100%: `chance 50%`".into(),
            (NotACondition, Pt) => "uma condição compara dois valores: `se volta == 2:`, `se compasso mod 4 == 0:`, `se acaso 50%:` ou `se par(volta):`".into(),
            (NotACondition, Es) => "una condición compara dos valores: `si vuelta == 2:`, `si compás mod 4 == 0:`, `si azar 50%:` o `si par(vuelta):`".into(),
            (NotACondition, En) => "a condition compares two values: `if loop == 2:`, `if bar mod 4 == 0:`, `if chance 50%:` or `if even(loop):`".into(),
            (SingleEquals, Pt) => "para comparar, escreva `==` (dois sinais): `se volta == 2:`; um `=` só dá nome ou valor".into(),
            (SingleEquals, Es) => "para comparar, escribe `==` (dos signos): `si vuelta == 2:`; un solo `=` da nombre o valor".into(),
            (SingleEquals, En) => "to compare, write `==` (two signs): `if loop == 2:`; a single `=` names or sets".into(),
            (NoSuchSection { name, closest }, Pt) => format!("não há seção chamada `{name}` na forma{}", maybe_pt(closest)),
            (NoSuchSection { name, closest }, Es) => format!("no hay ninguna sección llamada `{name}` en la forma{}", maybe_es(closest)),
            (NoSuchSection { name, closest }, En) => format!("there is no section called `{name}` in the form{}", maybe_en(closest)),
            (SectionOrder, Pt) => "seções não têm ordem de maior e menor: compare com `==` ou `!=`".into(),
            (SectionOrder, Es) => "las secciones no tienen orden de mayor y menor: compara con `==` o `!=`".into(),
            (SectionOrder, En) => "sections are neither greater nor smaller: compare with `==` or `!=`".into(),
            (ParityWhole { got }, Pt) => format!("`par` e `ímpar` olham um número inteiro, como `volta` ou `compasso`, e aqui vem {}", kind(*got, Pt)),
            (ParityWhole { got }, Es) => format!("`par` e `impar` miran un número entero, como `vuelta` o `compás`, y aquí viene {}", kind(*got, Es)),
            (ParityWhole { got }, En) => format!("`even` and `odd` look at a whole number, such as `loop` or `bar`, and this is {}", kind(*got, En)),
            (PrintInBlock, Pt) => "`mostrar` vai fora de padrões e seções, no corpo da peça; para olhar um compasso, escreva `no compasso 9: mostrar compasso`".into(),
            (PrintInBlock, Es) => "`muestra` va fuera de patrones y secciones, en el cuerpo de la pieza; para mirar un compás, escribe `en el compás 9: muestra compás`".into(),
            (PrintInBlock, En) => "`show` goes outside patterns and sections, in the body of the piece; to look at one bar, write `at bar 9: show bar`".into(),
            (ShowNotValue { name, by }, Pt) => format!("`{name}` é {}, e `mostrar` mostra valores: números, notas, durações (`seja passo = 2`, `mostrar passo`)", used_pt(*by)),
            (ShowNotValue { name, by }, Es) => format!("`{name}` es {}, y `muestra` muestra valores: números, notas, duraciones (`sea paso = 2`, `muestra paso`)", used_es(*by)),
            (ShowNotValue { name, by }, En) => format!("`{name}` is {}, and `show` shows values: numbers, notes, lengths (`let step = 2`, `show step`)", used_en(*by)),
            (CompareKinds { left, right }, Pt) => format!("não dá para comparar {} com {}: compare números com números, notas com notas, durações com durações", kind(*left, Pt), kind(*right, Pt)),
            (CompareKinds { left, right }, Es) => format!("no se puede comparar {} con {}: compara números con números, notas con notas, duraciones con duraciones", kind(*left, Es), kind(*right, Es)),
            (CompareKinds { left, right }, En) => format!("{} and {} do not compare: compare numbers with numbers, notes with notes, lengths with lengths", kind(*left, En), kind(*right, En)),
            (IfEmpty, Pt) => "falta o que acontece se a condição valer, depois de `:`: `se volta == 4: toque virada`".into(),
            (IfEmpty, Es) => "falta lo que pasa si la condición vale, después de `:`: `si vuelta == 4: toca redoble`".into(),
            (IfEmpty, En) => "what happens when the condition holds is missing after `:`: `if loop == 4: play fill`".into(),
            (ElseWithoutIf, Pt) => "`senão` vem logo depois de um `se`: `se volta == 4: toque virada senão: toque base`".into(),
            (ElseWithoutIf, Es) => "`sino` va justo después de un `si`: `si vuelta == 4: toca redoble sino: toca base`".into(),
            (ElseWithoutIf, En) => "`else` comes right after an `if`: `if loop == 4: play fill else: play base`".into(),
            (CondKind, Pt) => "`se` escolhe o que toca em cada compasso: um padrão (`toque`, `adicione`), um número, `fora`/`dentro`, uma dinâmica ou um verbo; uma linha, um movimento ou o andamento mudam com `no compasso` ou `a cada`".into(),
            (CondKind, Es) => "`si` elige lo que suena en cada compás: un patrón (`toca`, `añade`), un número, `fuera`/`dentro`, una dinámica o un verbo; una línea, un movimiento o el pulso cambian con `en el compás` o `cada`".into(),
            (CondKind, En) => "`if` chooses what plays in each bar: a pattern (`play`, `add`), a number, `out`/`in`, a dynamic or a verb; a line, a motion or the tempo change with `at bar` or `every`".into(),
            (CondWithTime, Pt) => "`se` já escolhe os compassos; para um compasso, compare `compasso`: `se compasso == 9: …`".into(),
            (CondWithTime, Es) => "`si` ya elige los compases; para un compás, compara `compás`: `si compás == 9: …`".into(),
            (CondWithTime, En) => "`if` chooses the bars already; for one bar, compare `bar`: `if bar == 9: …`".into(),
            (IfBeats { then, otherwise }, Pt) => format!("os dois caminhos de um `se` no compasso ocupam os mesmos tempos, e aqui são {then} e {otherwise}"),
            (IfBeats { then, otherwise }, Es) => format!("los dos caminos de un `si` en el compás ocupan los mismos tiempos, y aquí son {then} y {otherwise}"),
            (IfBeats { then, otherwise }, En) => format!("the two ways of an `if` in a bar take the same beats, and here they take {then} and {otherwise}"),
            (WrongKind { want, got }, Pt) => format!("aqui vai {}{}", wanted(*want, Lang::Pt), got.map_or(String::new(), |g| format!(", e veio {}", kind(g, Pt)))),
            (WrongKind { want, got }, Es) => format!("aquí va {}{}", wanted(*want, Lang::Es), got.map_or(String::new(), |g| format!(", y vino {}", kind(g, Es)))),
            (WrongKind { want, got }, En) => format!("this place takes {}{}", wanted(*want, Lang::En), got.map_or(String::new(), |g| format!(", and this is {}", kind(g, En)))),
        }
    }
}
