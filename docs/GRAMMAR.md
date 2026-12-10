# The grammar of Aratu

*Written on 9 December 2026 from the parser as it is on `main` (`69a6fdd`):
`crates/aratu/src/lex.rs`, `parse.rs`, `music.rs`, `motifs.rs`, `theory.rs`,
`tuning.rs`, `percussion.rs` and `words.rs`; updated the same day for phase 1
(values and expressions, `expr.rs`, section 2.7). It describes the language
as it is, not as it is planned; the plan is in
[DESIGN-NOTES.md](DESIGN-NOTES.md), "Toward a programming language". When the
parser and this file disagree, the parser is right and this file has a bug.*

Aratu is read in two layers. The **statement layer** cuts the text into
lines and blocks and reads each line as one statement. The **music layer**
reads what comes after `=` in a line of music: bar lines, beats and the
symbols inside them. The music layer is a small language of its own, a
literal, as a string or a number is a literal in other languages.

## 0. Notation

The grammar is written in EBNF, in the W3C style:

| Written | Means |
|---|---|
| `a b` | `a` then `b` |
| `a \| b` | `a` or `b` |
| `[ a ]` | `a` or nothing |
| `{ a }` | `a` any number of times, none included |
| `( a )` | grouping |
| `"x"` | the characters `x`, case-sensitive unless said otherwise |
| `KW(play)` | the keyword `play` **or any word that stands for it** in [`words.rs`](../crates/aratu/src/words.rs), compared folded: lower case, without accents (`Padrão`, `padrao` and `PATRÓN` are all `KW(pattern)`) |
| `WORD(once)` | the word itself, ignoring ASCII case, with no synonyms |
| `(* … *)` | a comment |

The synonym table is **not repeated here**: `crates/aratu/src/words.rs`
(`SYNONYMS`) is the single list, and chapter 21 of the manual shows it to
students. A word may stand for more than one keyword when they are expected
in different places: `compasso` is `KW(meter)` before `:` and `KW(bar)` after
`no`; `tempo` is `KW(tempo)` at the start of a statement and `KW(beat)` after a
bar number; `volta` is `KW(back)` in a motion. Section 4 says how the places
tell them apart.

Spaces separate words in the statement layer and **beats** in the music
layer, so the music layer is written without the convention that spaces may
go anywhere: where a production below shows no space, none may be written.

## 1. The text, lines and blocks (`lex.rs`)

```ebnf
piece        = { item } ;
item         = statement | block ;

(* Each physical line is a statement, after the comment is cut off. *)
comment      = "//" { any character but newline } ;

(* `;` separates statements on one line. *)
line         = statement { ";" statement } ;

(* A block opens with one or two names and `{` at the end of a line, and
   closes with a line holding only `}`; or it sits on one line. *)
block        = block_header "{" newline { item } "}"
             | block_header "{" statement { ";" statement } "}" ;
block_header = name [ name ] ;

(* A line that starts with a bar line goes on with the line of music above
   it (not inside a `list` block, where each line is a melody). *)
continuation = ( "|" | ":|" ) { any character } ;

name         = ( letter | "_" ) { letter | digit | "_" } ;
path         = name { "." name_part } ;           (* bass.reverb.mix *)
name_part    = ( letter | digit | "_" ) { letter | digit | "_" } ;   (* drums.808 *)
number       = [ "+" | "-" ] digit { digit } [ "." digit { digit } ] ;
integer      = digit { digit } ;                  (* no sign *)
```

`letter` is any Unicode letter, so `violão`, `refrão` and `canção` are names.
A block opened with statements after `{` must be closed by a line holding
only `}`: `}` at the end of a line of music is read as music.

## 2. Statements

```ebnf
statement    = definition
             | header
             | [ when ] action
             | loop_head ":" statement            (* phase 2: once a round *)
             | if_head ":" statement [ else_word ":" statement ] ;   (* phase 3 *)
if_block     = if_head "{" { item } "}" [ else_block ] ;
else_block   = KW(else) "{" { item } "}" ;        (* also `} senão {` on one line *)
if_head      = KW(if) cond ;
else_word    = KW(else) ;
cond         = cond_and { KW(or) cond_and } ;
cond_and     = cond_not { KW(and) cond_not } ;
cond_not     = KW(not) cond_not | "(" cond ")" | cond_atom ;
cond_atom    = expr cmp expr
             | BUILTIN(section) ( "==" | "!=" ) name   (* a section of the form *)
             | ( KW(even) | KW(odd) ) "(" expr ")"
             | KW(chance) expr ;                  (* a percentage *)
cmp          = "==" | "!=" | "<=" | ">=" | "<" | ">" ;
loop_block   = KW(for) loop_spec "{" { item } "}" ;
loop_head    = KW(for) loop_spec ;
loop_spec    = name ( KW(from) | member ) plain_expr KW(to) plain_expr
             | KW(each) name member "[" expr { [ "," ] expr } "]" ;
member       = WORD(in) | WORD(em) | WORD(en) ;   (* words::MEMBER *)
```

A condition is computed at each bar line (in a bar, at each beat). At the
start of a statement it may read `compasso`, `seção`, `acaso` and values;
in a bar `volta` and `tempo` too. Under `se` go `play`, `add`, a number
without a motion, `out`/`in`, a dynamic, a verb, `solo`, `breakdown` and
`drop`; the statement takes no time of its own (`se` chooses the bars). A
line called `se`/`si` (`si = | … |`, `se: out`) keeps its meaning, and `si`
in a bar is the note unless a word ending in `:` follows it.

A loop's bounds and items are fixed (`seja` values allowed, built-ins not);
it counts up or down by one. A loop has at most 256 rounds, and all the
loops of a piece's statements together at most 1024; a `seja` inside a
loop is told.

A header cannot follow a `when`: `at bar 9: tempo: 120` is an error (a number
is missing after `tempo`); the change is `at bar 9: tempo 120`.

### 2.1 When (`parse.rs`, `statement`)

```ebnf
when         = at | range | every | now ;

at           = KW(at) [ WORD(el) ] KW(bar) integer
               [ [ "," ] KW(beat) number ] ":" ;
range        = KW(from) [ WORD(el) ] ( KW(bar) | KW(bars) ) integer
               KW(to) [ WORD(el) | WORD(o) ] [ KW(bar) ] integer ":" ;
every        = ( KW(every) | WORD(a) KW(every) ) bar_number
               ( ( KW(bars) | KW(bar) ) [ "," ( KW(first) | KW(last) ) ]
               | KW(beats) | KW(beat) ) ":" ;    (* beats: a moving parameter only *)
now          = KW(now) ":" ;
```

Bars count from 1 (`at bar 0` and `every 0 bars` are errors); a beat counts
from 1 and may be fractional (`beat 2.5`); a range ends at or after its start.
The words that stand for `at` (`no`, `na`, `em`, `en`) are only read as `at`
when `bar` follows, since `em` is also `over`.

### 2.2 The frame of the piece (`parse.rs`, `header`)

```ebnf
header       = seed | meter_h | tempo_h | key_h | tuning_h | pickup_h | form_h ;

seed         = KW(seed) [ ":" ] ( KW(random) | integer ) ;
meter_h      = KW(meter) ":" meter_sig ;
tempo_h      = KW(tempo) ":" number [ WORD(bpm) ] ;   (* 10 to 400 *)
key_h        = KW(key) ":" key_name ;
tuning_h     = KW(tuning) ":" tuning ;
pickup_h     = KW(pickup) ":" KW(beat) integer ;      (* from 1 *)
form_h       = KW(form) ":" name [ times ] { name [ times ] } [ once ] ;
               (* with `once` the form plays through once and the piece ends *)

meter_sig    = integer "/" integer [ "=" integer { "+" integer } ] ;
               (* no spaces: 7/8 = 2+2+3; top 1 to 64; bottom 1, 2, 4, 8, 16 or 32;
                  the groups add up to the top *)
key_name     = note_letter_or_syllable [ accidentals ] [ mode ] ;
mode         = WORD(major) | WORD(maior) | WORD(mayor) | WORD(maj)
             | WORD(minor) | WORD(menor) | WORD(min) | WORD(m) ;

tuning       = tuning_clause { "," tuning_clause } ;
tuning_clause = temperament [ ( WORD(in) | WORD(em) | WORD(en) ) pitch_class ]
             | equal
             | reference ;
temperament  = WORD(just) | WORD(pythagorean) | WORD(meantone)
             | WORD(werckmeister) [ WORD(iii) | "3" ]
             | WORD(kirnberger) [ WORD(iii) | "3" ]
             | WORD(vallotti) | WORD(young) | … ;     (* the full list: tuning.rs, TEMPERAMENTS *)
equal        = integer ( "-edo" | "edo" | "-tet" | "tet" )
             | integer ( WORD(edo) | WORD(tet) )
             | ( WORD(equal) | WORD(igual) ) [ integer ] ;
reference    = note_letter_or_syllable [ accidentals ] [ integer ] "=" number [ "Hz" | "hz" ] ;
```

### 2.3 Definitions (`parse.rs`, `definition`; `motifs.rs`)

They are collected before any line is read, so they may be used above the
place they are written.

```ebnf
definition   = motif_def | row_def | let_stmt ;   (* let_stmt: section 2.7 *)
motif_def    = KW(motif) name [ params ] "=" beat_word { beat_word } ;   (* no bar lines *)
params       = "(" name { "," name } ")" ;        (* glued to the name; phase 2 *)
row_def      = KW(row) name "=" row_item { row_item } ;
row_item     = integer                                (* 0 to 11 *)
             | note_letter_or_syllable [ accidentals ] [ integer ] ;

list_block   = KW(list) name "{" { bars } "}" ;       (* one melody per line *)
pattern_block = KW(pattern) name [ params ] "{" { item } "}" ;   (* read when called *)
section_block = KW(section) name "{" { item } "}" ;
part_block   = name "{" { item } "}" ;                (* a block inside a part block adds to it *)
```

A motif is read as notes; if that fails and it reads as drums, it is drums.
A line called `row` or `motif` (`row = | c4 |`) is a line, not a definition.

### 2.4 Actions (`parse.rs`, `action`)

```ebnf
action       = line_def | param | play | add | tempo_change | meter_change
             | key_change | feel | gesture | part_command | show | transform
             | chain ;

(* `name = …` is a line when what follows is music, a parameter when the
   name has a dot or what follows starts with a number (but not `2[`) or
   with a value's name. *)
line_def     = name "=" ( music | arp_style ) ;     (* arp_style only for KW(arp) *)
param        = path "=" number_expr [ sweep ] ;

play         = KW(play) called [ times ] { "," called [ times ] } [ once ] ;
add          = KW(add) called [ once ] ;
called       = name [ "(" [ fixed { "," fixed } ] ")" ] ;   (* `virada(0.8)` *)

tempo_change = KW(tempo) fixed [ WORD(bpm) ] [ "->" fixed [ WORD(bpm) ] over ]
             | KW(tempo) WORD(primo)
             | WORD(a) KW(tempo)
             | ramp_word KW(to) fixed [ WORD(bpm) ] over ;
ramp_word    = WORD(rit) | WORD(rall) | WORD(accel)
             | WORD(ritardando) | WORD(rallentando) | WORD(accelerando) ;
meter_change = KW(meter) meter_sig ;
key_change   = KW(key) key_name ;

feel         = ( WORD(swing) | WORD(rubato) ) number [ "%" ]
             | KW(humanize) [ number [ WORD(ms) ] ] ;     (* 10 ms when not said *)

(* Only when no `:` follows: `drop: out` addresses a part called drop. *)
gesture      = KW(breakdown) | KW(drop) | KW(build) [ over ]   (* 4 bars when not said *)
             | WORD(solo) ( name | KW(off) | KW(all) )
             | KW(groove) name ;

part_command = name ":" part_order ;          (* KW(all) as the name: every part *)
part_order   = dynamic
             | KW(out) | KW(in)
             | cresc_word KW(to) dynamic over
             | WORD(fade) ( KW(out) | KW(in) ) over
             | feel
             | KW(duck) KW(by) [ article ] path [ number [ "%" ] ] [ KW(over) length ]
             | chain ;
cresc_word   = WORD(cresc) | WORD(crescendo) | WORD(dim) | WORD(decresc) | WORD(diminuendo) ;
article      = WORD(the) | WORD(o) | WORD(a) | WORD(os) | WORD(as)
             | WORD(el) | WORD(la) | WORD(los) | WORD(las) ;

show         = path "." ( KW(wave) | KW(roll) ) ;          (* path of one name or more *)
transform    = path "." verb ;                             (* a dotted path *)
verb         = KW(rotate) number
             | KW(density) number [ "%" ]
             | KW(velocity) number
             | KW(transpose) number [ WORD(st) ]
             | mirror
             | KW(augment) | KW(diminish)
             | ( KW(fast) | KW(slow) ) integer          (* 1 to 16 *)
             | KW(echo) length [ times ] ;              (* at most 8 times *)

chain        = path { "->" path } ;      (* bass: synth.saw -> lowpass; or alone in a part block *)
```

### 2.5 Shared pieces

```ebnf
value        = number [ "%" | unit ] ;
unit         = name ;                          (* any name but KW(over): Hz, kHz, ms, s, dB… *)
number_expr  = value                           (* as written: it gets a knob *)
             | expr ;                          (* section 2.7: a number, % or quantity *)
sweep        = ( "->" | "<->" ) number_expr KW(over) length
               { [ "," ] ( KW(back) KW(over) length | KW(loop) ) } ;
over         = KW(over) length ;
length       = expr ;                          (* a duration above 0: `4 bars`, `4 16ths`,
                                                  `0.5 bar`, `passo * 3` *)
unit_of_time = KW(bar) | KW(bars) | KW(beat) | KW(beats)
             | KW(eighth) | KW(eighths) | KW(sixteenth) | KW(sixteenths)
             | ( "8" | "16" ) ( "ths" | "th" ) ;
times        = ( "x" | "×" ) integer           (* x3, ×3 *)
             | integer [ " " ] "x" ;           (* 3x, or 3 x *)
fixed        = expr ;                          (* reading no built-in *)
bar_number   = plain_expr ;                    (* `9`, `refrão_começa`, `4 * 2` *)
once         = WORD(once) | ( WORD(uma) | WORD(una) ) WORD(vez) ;
dynamic      = "ppp" | "pp" | "p" | "mp" | "mf" | "f" | "ff" | "fff"
             | "sfz" | "sf" | "sffz" | "fp" ;
mirror       = "inv" | "invert" | "inversion" | "i" | "inversao" | "inverter"
             | "inverte" | "invertir"                   (* inversion *)
             | "retro" | "retrograde" | "r" | "retrogrado"  (* retrograde *)
             | "ri" | "retroinv" ;                      (* both; compared folded *)
```

The verbs' numbers (`rotate`, `density`, `velocity`, `transpose`,
`fast`, `slow`) and `echo`'s length are `fixed` expressions; `transpose n`
without a unit counts semitones and warns, `transpose n st` counts
semitones and `transpose n degrees` (`graus`, `grados`) degrees of the key.
`at bar`, `from bar … to …` and `every` take a `bar_number`.

### 2.6 Arpeggiator lines (`parse.rs`, `arp_style`)

```ebnf
arp_style    = arp_way { arp_step | integer ( KW(octaves) | KW(octave) ) } ;
arp_way      = KW(up) [ [ KW(and) ] KW(down) ] | KW(down) | KW(updown) | KW(random) ;
arp_step     = ( "8" | "16" | "32" ) ( "ths" | "th" | "nds" | "nd" )   (* 16ths *)
             | KW(eighth) | KW(eighths) | KW(sixteenth) | KW(sixteenths)
             | KW(triplets) | KW(beat) | KW(beats) ;
```

Octaves go from 1 to 4; the step is a sixteenth when not said.

### 2.7 Values and expressions (`expr.rs`, phase 1)

```ebnf
let_stmt     = KW(let) name "=" expr ;          (* seja, sea, let; never after a when *)

expr         = term { ( "+" | "-" ) term } ;    (* a "-" before ">" ends it: `->` *)
term         = unary { ( "*" | "/" | WORD(mod) ) unary } ;
unary        = "-" unary | "+" unary | primary [ expr_unit ] ;
primary      = decimal                          (* exact: 0.42 is 42/100 *)
             | note_value                       (* with its octave: lá2, c4, fá#3 *)
             | builtin
             | name                             (* a value *)
             | "(" expr ")" ;
plain_expr   = (* expr with no expr_unit, where a word after a number is the
                  statement's own: `every 4 bars`, `at bar 9 beat 3` *) ;
decimal      = digit { digit } [ "." digit { digit } ] ;   (* 15 digits at most *)
note_value   = note_letter_or_syllable [ accidentals ] octave ;
builtin      = BUILTIN(bar) | BUILTIN(loop) | BUILTIN(beat) | BUILTIN(section) ;
expr_unit    = unit_of_time | "st" | KW(degrees) | KW(degree) | "%"
             | "Hz" | "hz" | "kHz" | "khz" | "ms" | "s" | "dB" | "db" ;
```

`BUILTIN(…)` is a word of `BUILTINS` in `words.rs`, read only inside an
expression: `compasso`, `volta`, `tempo` (the beat) and `seção` in
Portuguese, `compás`, `vuelta`, `tiempo`, `sección` in Spanish. A unit binds
to the value right before it: `1/2 bar` is 1 divided by two bars, so a
fraction of a bar is `(1/2) bar` or `0.5 bar`.

What each sum gives (`Val` in `expr.rs`): numbers with numbers; a note plus
a number (or `n degrees`) is that many degrees up the piece's first key,
plus `n st` that many semitones; a duration, a percentage or a quantity
with a number for `*` and `/`, and with one of the same unit for `+` and
`-`; `a mod n` from 0 to `n - 1` for a whole `n` above 0. Anything else is
told (section 2.7 of DESIGN-NOTES.md lists the messages).

Where a value is read:

- after `seja … =`, at the top of the piece or in a block (seen only in
  that block);
- as a parameter's number (`number_expr`), which may read `compasso` at
  the top of the piece or in a part, and is then set again at each bar
  line;
- as a `fixed` number: a tempo, a verb's number, a length, a sweep's
  target, a bar number (`bar_number`);
- in a bar of a line of notes, in the forms of `value_use` (section 3),
  which may read `compasso`, `volta` and `tempo`;
- after a motif's `+` or `-` (`riff+passo`), a value holding a whole
  number of degrees or of semitones.

## 3. Music (`music.rs`)

```ebnf
music        = list_pick                       (* temas.2: the whole line *)
             | bars [ row_source ]
             | beat_word { beat_word } ;        (* no bar lines: one bar *)

list_pick    = name "." ( integer | KW(all) | KW(random) ) ;
row_source   = ( " from " | " desde " | " com " | " con " ) source
               [ KW(octave) integer ] ;
source       = "[" row_item { row_item } "]"
             | name [ "." row_form ] ;          (* a row, or a motif's notes *)
row_form     = ( "P" | "I" | "R" | "RI" ) integer
             | mirror [ integer ]               (* three letters or more *)
             | ( "prime" | "original" ) [ integer ] ;

bars         = [ bar_line ] bar { bar_line bar } [ bar_line ] ;
bar_line     = "|" | "||" | "|]" | "|:" | ":|" [ repeat ] | ":|:"
             | "|" integer                      (* |1 first ending *)
             | ":|" integer ;                   (* :|2 *)
repeat       = ( "x" | "×" ) integer ;          (* after :| , spaced: :| x4 *)

bar          = { marker } { beat_word } [ bar_loop | bar_if ] [ jump ]
             | "%" | "%%"                       (* alone in the bar *)
             | "-" [ repeat ]                   (* bars of rest: | - x8 | *)
             | name "." ( integer | KW(all) ) ;   (* a list's melody in its place *)
marker       = "segno:" | "fine:" | "coda:" ;   (* any case *)
jump         = ( "D.S." | "D.S" | "DS" | "D.C." | "D.C" | "DC" )
               [ "al" ( "fine" | "coda" ) ]
             | "to" "coda" ;

(* One word, no spaces inside except within brackets, braces and a
   Euclidean rhythm's parentheses. *)
bar_loop     = loop_head ":" beat_word { beat_word } ;   (* to the end of the bar;
                                                    at most 64 rounds *)
bar_if       = if_head ":" beat_word { beat_word }
               [ else_word ":" beat_word { beat_word } ] ;  (* to the end of the bar;
                                                    both ways the same beats *)
beat_word    = motif_use [ glued_repeat ]
             | value_use                        (* lines of notes only *)
             | integer "[" slots "]"            (* a group across that many beats *)
             | slots [ glued_repeat ] ;         (* repeat only after ] } ) *)
value_use    = name [ ( "+" | "-" ) ( integer | name ) [ "st" ] ]
             | name "+" note_value ;            (* `raiz+mi4`: a chord *)
glued_repeat = ( "x" | "×" ) integer | integer "x" ;
motif_use    = name [ args ] { "." mirror | ( "+" | "-" ) ( integer [ "st" ] | name ) } ;
               (* done left to right: `riff+2.inv` is not `riff.inv+2`; a move
                  by a built-in (`riff+volta`) comes last *)
args         = "(" expr { "," expr } ")" ;
               (* degrees of the key; st: semitones *)

slots        = { slot } ;
slot         = "_"                              (* hold one more part *)
             | "-"                              (* rest *)
             | "."                              (* = __ *)
             | "[" slots "]"                    (* a group sharing one part *)
             | "{" slots { "|" slots } "}"      (* one chosen each time round *)
             | "`" { "`" } hit                  (* grace note; flam, drag on drums *)
             | "(" hit ")" mods                 (* ghost note *)
             | hit ;

hit          = [ dynamic ":" [ " " ] ] sound mods [ euclid ] ;
euclid       = "(" integer "," integer [ "," integer ] ")" ;   (* hits, steps 1 to 64, turn *)
mods         = { "'"                            (* staccato *)
               | "!"                            (* marcato *)
               | "^" [ integer ]                (* fermata, how many times as long *)
               | "~"                            (* roll *)
               | "<" | ">"                      (* hairpins *)
               | "?" [ number "%" ]             (* chance; half when not said *)
               | ":" technique } ;
technique    = arp_word | trill [ "#" ] | trill "b"
             | "mord" | "mordent" | "mordente" | "mordi" ;
arp_word     = "arp" | "arpejo" | "arpegio" | "arpeggio" ;
trill        = "tr" | "trill" | "trinado" | "trino" ;
```

### 3.1 What a sound is, by the kind of line

The line's name decides the kind (`parse.rs`, `line_kind`): `KW(chords)` is a
chord line, `KW(strum)` a strum, a Brazilian percussion name
(`percussion.rs`, `Perc::named`) that instrument's strokes, a name in
`DRUM_LINES` or any line in a part from `DRUM_PARTS` a drum line, `KW(arp)`
followed by a way an arpeggiator, anything else a line of notes.

```ebnf
(* Notes *)
sound_pitched = note { "+" note }               (* notes together *)
              | "o" | "O" ;                     (* only before `from`: a place for a row's pitch *)
note         = note_letter_or_syllable [ accidentals ] [ octave ]
             | degree ;
note_letter_or_syllable = "c" | "d" | "e" | "f" | "g" | "a" | "b"    (* any case; upper case = accent *)
             | "dó" | "do" | "ré" | "re" | "mi" | "fá" | "fa"
             | "sol" | "lá" | "la" | "si" ;
accidentals  = ( "#" | "♯" | "b" | "♭" ) [ "#" | "♯" | "b" | "♭" ] ;
octave       = digit [ digit ] ;                (* carried to the next note when left out *)
degree       = integer [ accidentals ] { "," } ; (* 1 to 21 in the first key; `,` an octave down *)

(* Drums: one letter per stroke; upper case = accent *)
sound_drums  = "c" | "o" | "b" | "s" | "r" | "x" | "t" | "m" | "f" | "k" | "p" ;

(* Brazilian percussion: the instrument's own letters (percussion.rs) *)
sound_perc   = stroke_letter ;

(* Strums *)
sound_strum  = "d" | "u" | "m" | "g" | "t" ;

(* Chord lines: one word per chord, the bar shared equally *)
chord_word   = chord [ ":" arp_word ] | "_" | "-" | "N.C." | "N.C" | "NC" | "n.c."
             | "{" chord { "|" chord } "}" ;
chord        = chord_root [ quality ] [ "/" chord_root ]
             | roman ;
chord_root   = upper_letter [ accidentals ] | solfege_syllable [ accidentals ] ;
quality      = quality_token { quality_token } ;  (* theory.rs, Chord::parse_from, TOKENS *)
roman        = [ accidentals ] numeral [ quality ] [ "/" roman ] ;  (* I vi IV V7/V vii° bVII *)
```

## 4. Rules that EBNF does not say

These are decided by the parser with lookahead or by the line's context;
they are part of the grammar as much as the productions are.

1. **Line or parameter.** `name = …` is a parameter when the left side has a
   dot (`bass.volume = 1`) or the right side starts with a number that is not
   a tuplet (`volume = 0.5`, but `hh = 2[c c c] c c` is music), or with a
   value's name (`volume = forca`). A bare name with a number, `x = 3`, is a
   parameter for every part, and an unknown one only gets a warning; a line
   given a value (`melodia = raiz`) is told to write bars. `seja = | … |` is a
   line called `seja`: `seja` is the keyword only before a name.
2. **A line of music** is recognised by `|` after `=`, or nothing after `=`
   (the bars on the next lines).
3. **Gesture or part.** `drop`, `build`, `breakdown`, `solo` and `groove` are
   gestures unless `:` follows (`drop: out` addresses a part called `drop`).
4. **Headers need a colon, changes do not**: `tempo: 120` is the frame,
   `tempo 120` a change. `seed` takes either. `tempo = 120` is read as an
   unknown parameter.
5. **Repeat counts** are a separate word in statements (`play groove x3`,
   `form: a x2`, `echo 1 eighth x3`, `:| x4`, `- x8`) and glued in a beat
   (`[e d c d]x4`, `riffx4`), because a spaced `x` is the crash in a drum line.
6. **Motifs before notes.** In a beat, a motif's name is looked up before
   the notes; since a motif, row or list may not be named like a note
   (`e`, `sol`, `sib`, `dó4`), nothing written as a note is ever a motif.
7. **`from` in a row rhythm** is `from`, `desde`, `com` or `con`, never `de`
   or `do`, which are notes.
8. **Choice or block.** `{` after one or two names at the end of a line opens
   a block; anywhere else it is a choice.
9. **Short words.** `a`, `o`, `e`, `de`, `do`, `no`, `em` are notes, articles
   or keywords depending on the place; they are keywords only where nothing
   else could be meant (the tests in `words.rs` and `tests/syntax.rs`).

## 5. How this file was checked

Every production above was compiled through `aratu::compile` and rendered
with `aratu::schedule::render` (bars 0 to 5) by a throwaway test, run with
`cargo test -p aratu`. The probes and what came back (`ok` means no message;
`n ev` is the number of events rendered):

| Production | Example compiled | Result |
|---|---|---|
| `meter_h` | `meter: 7/8 = 2+2+3`, `compasso: 3/4` | ok |
| `tempo_h` | `tempo: 96 bpm`, `andamento: 96`, `bpm: 120` | ok |
| `key_h` | `key: Bb`, `tom: lá menor` | ok |
| `tuning_h` | `afinação: 19-edo, lá = 415 Hz`, `tuning: werckmeister iii` | ok |
| `pickup_h` | `anacruse: tempo 4` | ok |
| `seed` | `seed 7`, `seed: 7`, `semente 7`, `seed random` | ok |
| `form_h`, `times` | `form: intro verse x2`, `… 2x` | ok, 4 ev |
| `form_h` | `form: intro ×2` | error: `×2` does not belong here |
| `form_h`, `once` | `form: intro verse x2 once`, `forma: intro verso uma vez`, `forma: intro estrofa una vez` | ok: the piece ends after the form |
| `line_def`, `continuation` | `bass = \| a2 _ e2 _ \|` then `  \| f2 _ c3 _ \|` | ok, 8 ev |
| `part_block` | `bateria { chimbal = cc cc cc cc; bumbo = b - b - }` | ok, 40 ev |
| `chord_word` | `\| Dó \| Rém \| Sol7 \| N.C. \|`, `\| I \| vi \| IV \| V7/V \|`, `\| C6/9 \| G7alt \| Am7b5 \| Cmaj7/E \|` | ok |
| `sound_perc` | `pandeiro = pd td pd td` | ok, 32 ev |
| `note`, `degree` | `\| dó4 ré mi fá \|`, `\| 1 3 5 8 \| 3b 5, 1 _ \|` | ok |
| `slot` | `\| c4 _ - . \|`, `\| [d4 e] f g a \|`, `\| c4+e4+g4 _ _ _ \|`, `\| {c4\|g4} d e f \|` | ok |
| `beat_word` tuplet | `\| 2[c4 d e] f g \|` | ok |
| `mods`, `technique` | `\| c4' d! e^ f^3 \|`, `\| c4? d?30% E f \|`, `\| c5:tr d:mord e:tr# f \|`, `\| c4:arp d e f \|`, `\| c4~ d e f \|` | ok |
| `hit` dynamic | `\| p:c4 d mf: e f \|` | ok |
| `hit` dynamic before a group | `\| p:[c4 d] e< f> \|` | read as written; the example has three beats, so the bar-length error is right |
| grace, ghost | `` \| `d5 c5 d e f \| ``, `` sd = - (s) - ``s `` | ok |
| `euclid` | `hh = c(3,8)`, `bd = b(3,8,2)` | ok, 12 ev |
| `bar_line`, `repeat` | `\|: c4 d e f :\| x4`, `\|: … \|1 … :\|2 … \|` | ok |
| `bar` simile, rests | `\| c4 d e f \| % \| %% \|`, `\| - \| - x8 \|` | ok |
| `bar` rests glued | `\| -x8 \|` | error: `x8` is not a note |
| `marker`, `jump` | `segno: … D.S. al fine` | ok |
| `glued_repeat` | `[e4 d c d]x4`, `[e4 d c d]4x`, `[e4 d c d]×4`, `riffx4`, `riff4x` | ok, 64 ev |
| `glued_repeat` spaced | `\| [e4 d c d] x4 \|`, `\| riff x4 \|`, `hh = [cc] x4` | error (in the drum line: `4` has no meaning here) |
| `motif_use` | `riff+1 riff-1 riff+3st`, `riff.inv riff.retro riff.ri riff.ri+2`, `riff.invert riff.I riff.R`, `riff.inv+2` | ok |
| `motif_use` order | `riff+2.inv` | error: `riff` is not a note |
| `motif_def` | `motivo b = riff riff` | ok |
| `motif_def` with bars | `motif riff = \| e4 d c d \|` | error, told clearly |
| `row_source` | `from serie.P0 octave 4`, `from serie.RI3`, `from serie.inv5`, `from serie.ri`, `com serie oitava 3`, `from [0 4 7]`, `from riff` | ok, 16 to 20 ev |
| `list_pick` | `temas.2`, `temas.all`, `temas.random`, `temas.todas` | ok |
| `bar` list melody | `\| temas.1 \| temas.2 \|`, `\| temas.all \|` | ok |
| `bar` list melody | `\| temas.random \| temas.2 \|` | error, and the message contradicts itself (see section 6) |
| `play`, `times` | `play groove x3, fill`, `play groove 3x, fill` | ok |
| `play` | `play groove ×3, fill` | error: `×3, fill` does not belong here |
| `every` | `every 4 bars: play fill`, `a cada 8 compassos, primeiro: adicione crash` | ok |
| `every` | `every 2 beats: play fill` | error: `bars` is missing |
| `at`, `once` | `at bar 4: play fill once`, `no compasso 4: toque fill uma vez`, `at bar 4, beat 2.5: play fill` | ok |
| `range` | `from bar 3 to 4: play fill`, `do compasso 3 ao 4: toque fill`, `desde el compás 3 hasta el 4: toca fill` | ok |
| `now` | `now: play fill once` | ok |
| `tempo_change` | `at bar 3: tempo 130`, `tempo 120 -> 140 over 4 bars`, `rit to 80 over 2 bars`, `accel to 140 over 6 beats`, `a tempo`, `tempo primo` | ok |
| `meter_change`, `key_change` | `at bar 3: meter 3/4`, `at bar 3: key E minor` | ok |
| `line_def` with a time | `at bar 3: bass = …`, `from bar 3 to 4: bass = …` | ok |
| `part_order` | `piano: mf`, `piano: cresc to ff over 4 bars`, `piano: dim to p over 2 beats`, `all: fade out over 8 bars`, `piano: fade in over 2 bars`, `piano: fora`, `todos: fora`, `piano: rubato 10%`, `piano: swing 55%` | ok |
| `feel` | `swing 60%`, `humanize 5 ms` | ok |
| `param`, `sweep` | `bass.reverb.mix = 0.42`, `… = 300 Hz -> 4 kHz over 4 bars`, `<->`, `, back over 2 beats`, `, loop`, `em 1 compasso, repete`, `, volta em 2 tempos`, `over 0.5 bars` | ok |
| `param` for every part | `volume = 0.5`, `reverb.mix = 0.5`, `master.reverb.decay = 3 s` | ok |
| `value` unit | `bass.volume = 1 banana` | warning: not measured in banana |
| `length` | `over 4 16ths` | error: a length is missing |
| `chain` | `bass: synth.saw -> lowpass -> reverb`, `todos: chorus -> delay` | ok |
| `verb` | `hh.rotate 1`, `hh.density 50%`, `hh.velocity 0.8`, `melody.transpose +12`, `… +3st`, `melody.inv`, `.invert`, `.I`, `.retro`, `.ri`, `.augment`, `.diminish`, `.fast 2`, `.slow 2`, `.echo 1 eighth x3`, `.echo 1 eighth 3x`, `.transpor +12`, `.rapido 2` | ok |
| `verb` | `hh.velocity 80%` | error: `%` does not belong here |
| `verb` | `melody.fast 1.5` | error, told clearly |
| `verb` | `melody.echo 2 16ths` | error: a length is missing |
| `transform` with a time | `at bar 3: melody.transpose +12`, `every 4 bars: melody.transpose +12` | ok |
| `duck` | `pad: duck by kick 60% over 3 sixteenths`, `pad: abaixa com o bumbo`, `pad: duck by kick 0.6` | ok |
| `arp_style` | `arp = up 16ths 2 octaves`, `arp = up and down eighths`, `arpejo = sobe e desce colcheias`, `arp = up triplets` | ok |
| `arp_style` | `arp = up 4 sixteenths` | error: the steps are missing |
| `gesture` | `breakdown`, `build over 8 bars`, `build`, `drop`, `solo bass`, `solo off`, `groove house`, `levada samba` | ok |
| `show` | `bass.wave`, `drums.hh.roll`, `baixo.onda` | ok (`baixo` with no such part: a warning) |
| unknown lines | `hello world`; `ply groove`; `patern groove { … }` | error; "did you mean `play`", "did you mean `pattern`" |
| planned words | `let x = 3`, `seja x = 3`, `if bar > 2: play fill` | error: I don't understand this line |
| planned words | `for i in 1 to 4: play fill` | error: did you mean `form`? |

Pairs of pieces were also rendered over sixteen bars and their events
compared:

| Piece A | Piece B | Same events? |
|---|---|---|
| `motif riff = [e4 d c d]`, `\| riff+2 riff riff riff \|` | the same notes written out, `[g4 f e f]` first | yes: `+2` is two degrees |
| `m.transpose +2` | `m.transpose +2st` | yes: `transpose` counts semitones |
| `m.augment` | `m.slow 2` | yes |
| `[e4 d c d]x4` | `[e4 d c d]4x` | yes |
| `tempo: 100`, `m = \| c4 d e f \|` | `andamento: 100`, `m = \| dó4 ré mi fá \|` | yes |
| `hh.density 50%` | `hh.density 50` | yes |
| `every 4 bars: play fill x2` | `every 4 bars: play fill` | yes: the `x2` does nothing |
| `every 4 bars: play fill, groove` | `every 4 bars: play fill` | yes: `, groove` does nothing |
| `every 4 bars: play fill once` | `every 4 bars: play fill` | yes: `once` does nothing |
| `hh = c? c? c? c?` | the same line with `// a comment` above it | **no** |
| `bass = \| c2 _ _ _ \|`, `hh = c? c? c? c?` | `bass = \| c2 _ d2 _ \|`, the same `hh` | **no** |
| `hh = c? c? c? c?` | `hh = c?  c? c? c?` (two spaces) | **no** |
| `hh = {c\|o} …` then `seed 7` | `seed 7` then the same `hh` | **no** |

## 6. Where the parser and the manual disagree

*Settled the same day, in the pull request after this file (see
DESIGN-NOTES.md, "The key of chance, and the bugs of the review"): chance
no longer depends on where a symbol is written; `every …: play a x2, b`
plays the whole phrase, and `once` after `every` is an error; a motif, row
or list named like a note, and a pattern or section written twice, are
errors; `| temas.random |` alone is the whole line drawn, and with other
bars it is told honestly; `transpose` and `rotate` take whole numbers, and
`density` below 1 needs `%`. The list below is what was found.*

**Accepted, but not in the manual** (Portuguese manual, `book/pt/manual.md`):

- `seed: 7` with a colon; `bpm: 120` as the tempo header.
- `×` as a repeat sign in a beat (`[e d c d]×4`).
- `DS`, `DC`, `D.S`, `D.C` without the dots.
- `32nds` steps for the arpeggiator; `sobedesce` (`updown`) as one word.
- `fade in over …` (only `fade out` is shown); `decresc`; `solo all` for `solo off`.
- Chord spellings `Δ` and `ø` (`CΔ7`, `Dø`); the manual shows `7M`, `º` and `°`.
- `stick` as a drum line name; `agbe`, `caxixi`, `chocalho` and `ferrinho`
  for percussion lines.
- `3 x` (a spaced `x` after a number) in `play` and `form`.
- `every …: play a x2, b` and `every …: play a once`: accepted, and
  everything after the first name is ignored without a word.
- A motif, list or row named like a note (`e`, `sol`, `do`): the note is
  silently replaced in every beat.
- Two patterns with the same name are merged without a warning (two lines
  with the same name get one).
- A fractional number where a whole one is needed is cut without a word:
  `melody.transpose -1.5` is `-1`, `hh.rotate 1.5` is `1`.
- `hh.density 0.5` is half a percent (the line goes almost silent), not
  half the hits.

**In the manual, but not accepted, or not as said:**

- Chapter 14: "each bar of a line can also be a melody of the list"; a
  bar holding `temas.random` is rejected, and the message says
  *the list `temas` has no `.random`: pick `.1`, `.2`…, `.all` or `.random`*,
  contradicting itself.
- Chapter 16: "changing one line does not change how the others
  improvise" (and the comment on `Line::seed_key` in `model.rs`). It does:
  a chance draw is keyed by the symbol's byte offset in the whole text
  (`schedule.rs`, `lay_out`: `0x5eed ^ h.span.start`), so a comment added
  above, a longer line above, or an extra space before the symbol gives
  another improvisation, with the same seed. Moving `seed 7` from the end to
  the start of the piece changes it too.

*Phase 1 settled, of the list below: `×3` and `3x` everywhere a count
goes; `16ths` and `8ths` and fractions in every length; `+n` is degrees and
`+n st` semitones everywhere, `.transpose n` warning without a unit;
percentages in `velocity`. Still as found: `riff+2.inv`, the arpeggiator's
steps, `every` in bars only.*

**Same idea, different spellings** (what is left of the 16 October review;
the proposal to unify them is in DESIGN-NOTES.md):

- Repeat counts: spaced in statements, glued in beats; `×` only in beats;
  a spaced `x4` in a beat is told as a wrong note or a crash.
- `+2` after a motif is two **degrees**; `.transpose +2` on a line is two
  **semitones**. Lines cannot move by degrees, nor motifs by a verb.
- `riff.inv+2` is accepted and `riff+2.inv` is not.
- Lengths: `over`, `echo` and `duck` take `bars`, `beats`, `eighths`,
  `sixteenths`; the arpeggiator takes `16ths`, `8ths`, `32nds`, `eighths`,
  `sixteenths` but no count; `16ths` is refused after `over` and `echo`;
  `every` takes only bars.
- Percentages: `density 50` and `density 50%` are the same; `velocity 0.8`
  is a factor and `velocity 80%` is refused; `duck` takes `70%` or `0.7`;
  chance takes only `?30%`.
- `HEADERS` in `suggest.rs` lacks `tuning`, so a misspelt `tunning:` gets
  no "did you mean".

## 7. Size

Sections 1 to 3 hold 142 productions, each name defined once: the 110 of
the language as it was on `69a6fdd`, 14 for phase 1 (values, expressions,
the numbers that take them, the value in a bar), 8 for phase 2
(parameters, arguments, calls, loops) and 10 for phase 3 (conditions,
in statements and in bars). Nine rules sit outside EBNF (section 4).
`words.rs` holds 83 keywords with 208 Portuguese and Spanish words for them,
four built-ins with eight, and three words for a loop's `in`;
`words::CONTEXTS` says which keywords each place expects.
