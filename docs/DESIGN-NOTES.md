# Design notes on the syntax

*October 2026. A record of a design discussion and the recommendations that
came out of it. Nothing here is final.*

## Where the discussion started

A first sketch wrapped the piece in program structure:

```
fn void main (time_signature, tempo, key_signature) {
  const time_signature: 4/4
  let mut tempo: 120
  let mut key_signature: C

  fn Drum_kit (ostinato) {
    ostinato.measure(32) {
      hh.sub::8 = c c c o c c c o      // c = closed, o = open
      bd.div::4 = b b b b
      sd.div::4 = ~ ~ s ~
    }
  }
}
```

with tempo changes by measure (`In measure(30) -> tempo = 130`), an anacrusis
declared at the start (`Meter.anacrusis(4/4::4)`), and effects opened with
`Init Bass.reverb ->`, after which the editor draws a knob next to an editable
number.

## Principles agreed on

1. **Change the music, do not rewrite it.** A local change needs a local edit:
   changing the hi-hat is one line, and it does not restart anything else.
2. **Composition and performance are two uses of one language.** Blocks and
   sections organise a piece; short statements change it while it plays.
3. **Named patterns.** Material is prepared ahead (`pattern groove`,
   `pattern fill`) and chosen, combined and transformed live (`play fill`).
4. **Changes land on musical time.** `at bar 30:` schedules a change; an edit
   made while playing takes effect at the next bar line unless asked
   otherwise.
5. **Transformations with a musical meaning.** `rotate`, `density`,
   `velocity`, `transpose`, each predictable.
6. **Every parameter is reachable from code and from a control**, both bound to
   the same value in the engine, kept in step both ways, and changed without
   clicks (smoothing in the engine).
7. **Judge the language by the effort of changing a piece live**, not only by
   the code needed to write it: write a 64-bar performance twice, as a
   composition and as the shortest live version, and simplify the language if
   the live version needs much rewriting.

## Recommendations

**1. No program ceremony.** `fn`, `void`, `main`, `const`, `let mut` and `::`
are words for programmers. A musician reading `fn void main()` learns nothing
about the music, and the phrase is not valid in Rust or C. Aratu is
written *in* Rust; it does not have to look like Rust. The file is the piece,
and its first lines set the frame:

```
meter: 4/4
tempo: 120
key: C major
pickup: beat 4
```

Everything can change at a bar line, so there is no need to mark what is
mutable.

**2. One pattern line fills one bar.** The number of steps sets the
subdivision: eight steps in 4/4 are eighths, four are quarters, sixteen are
sixteenths. This keeps the compactness of TidalCycles and Strudel
mini-notation while fixing its timing problem, because the unit is now the
measure a musician counts, not an abstract cycle.

```
drums {
  hh = c c c o c c c o      // 8 steps: eighths
  bd = b - - b b - - -
  sd = - - s - - - s -
}
```

A line can span bars with a bar line (`| ... | ... |`), and the subdivision
can be stated where the count alone is not enough (`hh/16 = ...`).

**2b. Rhythms inside a beat (refines 2).** Musicians count beats and
subdivide each one ("1 e & a"). Three rules cover the common rhythms:

1. A space separates beats: a line in 4/4 has four groups, and the checker
   says so when it does not ("this bar has 5 beats, but the meter is 4/4").
2. Letters written together divide their beat into equal parts: `c` is a
   quarter, `cc` two eighths, `cccc` four sixteenths, `ccc` an eighth-note
   triplet with no special syntax.
3. `_` holds the previous note for one more part; `-` is a rest.

| Rhythm in one beat | Written | Why |
|---|---|---|
| four sixteenths | `cccc` | four equal parts |
| sixteenth, sixteenth, eighth | `ccc_` | four parts, the last note lasts two |
| sixteenth, eighth, sixteenth | `cc_c` | the middle note lasts two parts |
| dotted eighth, sixteenth | `c__c`, or `c.c` as a shorthand | the first note lasts three parts of four |
| eighth-note hi-hat for a bar | `cc cc co cc` | four beats of two eighths |

In 6/8 the beat is a dotted quarter, so `ccc ccc` is a bar as a musician
counts it. `|` stays the bar line, as in a score, rather than a separator
inside a beat. This replaces "the number of steps sets the subdivision" from
recommendation 2: the beat, not the bar, is the unit that is divided.

The question was raised by a first proposal that used `|` inside a beat
(`cc|c` for sixteenth, sixteenth, eighth); the rules above give each of its
cases a single reading.

**2c. Accents.** An upper-case step is accented: `cC cc` accents the "and"
of the first beat. Pitched lines are written in lower case, as LilyPond does
(`c4 e4 g4`), so that `C4` can mean an accented C4. Chord symbols keep their
usual spelling (`Am`, `F`, `G7`).

**2d. Chords as a lead sheet.** A chord progression is written the way a
lead sheet (a *cifra*) writes it, and the beat rule applies one level up:
what shares a bar divides it equally.

```
chords = | Am | F | C G | G |      // C and G take half a bar each
chords = | Am _ _ F |              // Am for three beats, F for one
```

This replaces an earlier sketch, `chord(Am(1/2), F(1/2), C, G).measure(1)`,
where unmarked chords last the default length and marked ones a fraction of
a bar: the bar lines say the same with no parameters.

**2e. Strumming.** A strum pattern uses the beat rules with its own symbols:
`d` down, `u` up, `m` muted (a chuck), `g` a golpe on the top (added on 15
October 2026 for flamenco: the wood sounds, not the strings), `t` a down strum and a golpe together
(*tudo junto*, *todo junto*, *together* in the three languages), `-` the hand
passes without striking, `_` hold, and upper case for an accent.

```
guitar {
  chords = | Am | F | C G | G |
  strum  = D du -u du             // the common pop strum
}
```

The pattern repeats over every chord, so a live change of strum is one line
and the chords change on their own at the right bar. Under the hood a down
strum sounds the chord's strings low to high a few milliseconds apart and an
up strum high to low, the spread set by tempo and accent; this needs a table
of chord shapes on the fretboard (Am = x02210 and so on). The sound can come
from guitar samples made with Parabolic or from Manguebyte's plucked-string
model. An earlier sketch applied the strum with an arrow
(`guitar.chord(Am, F, C, G).measure(1) -> d d u d`); the arrow is kept for
signal flow (recommendation 5), so the strum is an assignment.

**2f. Dynamics and expression.** Score words, written two ways: inside a
bar for composing, as one short line for changing a piece live.

- Marks: `ppp pp p mp mf f ff fff`, plus `sfz` and `fp`. Inside a bar a mark
  is attached to the beat it starts with a colon, so it is not counted as a
  beat: `| p:c4 e4 g4 c5 |`. A space after the colon is allowed (`p: c4`),
  since every other colon in Aratu is followed by one.
- Hairpins as in a score: `<` crescendo and `>` diminuendo, from the beat
  they follow to the next mark: `| p:c4< d4 e4 f4 | f:g4 |`.
- Live: `piano: cresc to ff over 4 bars`, `drums: dim to p over 2 bars`,
  `all: fade out over 8 bars`.
- Each mark is a fixed velocity (ppp 16, pp 33, p 49, mp 64, mf 80, f 96,
  ff 112, fff 127, the convention notation programs use); an upper-case
  accent adds to it.

**2g. Tempo changes.** `rit to 90 over 2 bars` (`rall` too),
`accel to 140 over 4 bars`, `a tempo` back to the tempo before the change,
`tempo primo` back to the first tempo, a fermata as `^` on a note (`g4^`,
twice its length by default) or `fermata 3 beats`. For the engine, a tempo
ramp is integrated (the position of a beat under a linear ramp has a closed
form), so events stay on their exact sample during a rit.

**2h. Rubato is robbed time that is given back.** `piano: rubato 10%`
stretches and shrinks the beats inside the phrase and arrives at the bar
line on time, so one part breathes while the others keep the pulse;
`all: rubato` bends the whole piece. Separate from it: `humanize` (small
random deviations of timing and velocity) and `swing 60%`.

**2i. Repeats.** Two kinds, which work differently.

*Repeats in the form* use the score's signs, in the text form ABC notation
has long used: `|:` and `:|` around a passage (played twice, or `:| x4`),
`|1` and `|2` for first and second endings, `%` for a measure repeat (the
shape of the sign itself) and `%%` for two bars, and the jumps: markers
`segno:`, `coda:` and `fine:` at the start of a bar, jumps `D.C.`, `D.S.`,
`D.C. al fine`, `D.S. al coda` and `to coda` at the end of one. Sections
repeat in a form line: `form: intro verse x2 chorus verse chorus x2 outro`.
The engine unrolls all of this into one timeline, as a musician reads a
score with its jumps, and the editor shows the unrolled form with its
brackets. A jump with no marker is reported in a musician's words ("there is
a D.S. at bar 24 but no segno before it").

*Repeats while playing* need no sign, because patterns loop; what is needed
is a way to say when to vary: `every 4 bars: drums fill` (the fourth bar of
every four), `every 8 bars, first: crash`, `play groove x3, fill` (a
four-bar phrase that loops).

**3. Simple words for time.** `pickup: beat 4` instead of
`Meter.anacrusis(4/4::4)`; `at bar 30: tempo 130`; a ramp as
`tempo 120 -> 140 over 4 bars`.

**4. Numbers are the controls.** Instead of a separate `Init Bass.reverb ->`
statement, any number assigned to a parameter is drawn by the editor as a
control beside it, shaped by the parameter itself: range, unit, and scale
(a cutoff knob is logarithmic and reads in hertz, a mix knob reads 0 to 1).

```
bass {
  pattern = C2 - C2 G1
  reverb.mix = 0.42        // the editor draws a knob here
  lowpass.cutoff = 800 Hz  // and a logarithmic one here
}
```

Turning the knob rewrites the number in the text, so the code stays the
single source of truth: saving the file saves the performance. Inline controls
exist elsewhere (Strudel's sliders, Bret Victor's work on live programming);
what is new here is that the control comes from the engine's own parameter
description, through Manguebyte's parameters and widgets.

**5. The arrow is signal flow.** Musicians know signal chains from
pedalboards and mixers, so `->` reads as "into":

```
bass: synth.saw -> lowpass -> reverb
```

Writing `bass.reverb` on its own adds the effect with its defaults and shows
its panel.

**6. Transformations as short verbs.** `hh.rotate 1`, `hh.density 50%`,
`drums.velocity 0.8`, `bass.transpose +12`, usable on a part, a pattern or a
whole section, each with an exact musical definition in the documentation.

## Notes on the first interface mock-up

The layout is right: code on the left, the panel the code produces on the
right (instruments, effects with knobs, patterns, quick transformations) and
the timeline at the bottom. Details to fix in the next version: the line
numbers repeat (two 23s, two 33s); `main` opens a brace that never closes;
the status bar names the language "Rust", which tells a user they are writing
Rust. The knobs on the panel and in the code would be one and the same
control.

## The name

**Decided (15 October 2026): Aratu.** Candidates tied to manguebeat and
maracatu, checked free as crate names on crates.io and unused by any
live-coding project on GitHub (15 October 2026):

| Name | What it is | Why it fits |
|---|---|---|
| **Baque** | the beat of maracatu (*baque virado*, *baque solto*) | it means "the beat": a rhythm language called Baque, short and easy in any language |
| **Gonguê** | maracatu's iron bell, which keeps time for everyone | that is the language's job; the accent becomes `gongue` in code and URLs |
| **Alfaia** | maracatu's bass drum | strong and recognisable |
| **Aratu** (chosen) | a mangrove crab | echoes Manguebyte's crab and the mangue itself |
| **Frevo** | Recife's rhythm | Recife in general rather than manguebeat |

A trademark search (INPI) is needed before a name is final.

## Still to represent

In order of how often musicians need them:

1. **Articulations**: staccato, legato (slurs), tenuto, marcato; ghost notes
   in parentheses as in drum notation (`(s)`); flams, drags and rolls;
   glissando, slides and bends; vibrato and trills; grace notes; arpeggiated
   (rolled) chords.
2. **Harmony by function**: scale degrees and Roman numerals (`I vi IV V`);
   modulation (`at bar 17: key D major`); voicings (close, open, drop 2) and
   tensions (`G7b9`); arpeggio patterns assigned like a strum
   (`arp = up 8ths`).
3. **Meter**: additive meters (7/8 as 2+2+3, essential for frevo and much
   music of the Northeast of Brazil); tuplets that span beats (a half-note
   triplet), which the beat rules do not cover yet; polyrhythm (3 against 2)
   and polymeter (parts in different meters); metric modulation.
4. **Brazilian feel**: `swing 60%` is jazz swing. The pushed sixteenths of
   samba, maracatu and frevo are different; `feel samba`, `feel maracatu`,
   `feel frevo` would be a cultural strength no live-coding language has.
5. **More voices and instrument techniques**: two voices in one part, the
   piano's sustain pedal, breath marks and caesura, 8va.
6. **Chance**, which live coders expect: "maybe" (`s?`) and "one of"
   (`{a|b}`), a musician's *ad lib*.

**Open:** how staccato is written: a mark after the note (`c4'`, close to a
score) or a word (`stacc c4 e4`, easier to remember).

## Proposal for what is still missing

One principle: **what is used often gets one character; what is rare gets a
word.** Each kind of line (drums, strum, pedal) keeps its own symbols, as the
strum already does with `d u m`.

**Articulations, frequent ones, one character after the note:**

| Score | Aratu | Why |
|---|---|---|
| staccato | `c4'` | the apostrophe recalls the dot |
| marcato | `c4!` | stronger than an upper-case accent |
| tenuto | `c4=` | the score's dash |
| slur (legato) | `c4~d4~e4` | the tilde joins the notes |
| ghost note (drums) | `(s)` | exactly as in drum notation |
| grace note, flam, drag | `` `d4 c4 ``, `` `s ``, ``` ``s ``` | the backtick is the small note before |
| roll, tremolo | `s*` | |
| fermata | `g4^` | already decided |

**Rare techniques, a word after a colon** (the colon already attaches marks):
`c4:trill`, `g4:vib`, `c4:gliss g4`, `e4:bend+2`, `Am:arp` (rolled chord).

**Harmony by function.** Roman numerals in a progression,
`chords = | I | vi | IV | V |`, relative to `key:`, with secondary dominants
(`V7/V`) and borrowed chords (`bVII`). Arpeggios assigned like a strum, with
chord-tone numbers (1 root, 3 third, 5 fifth, 7 seventh, 8 octave) and the
beat rules: `arp = 13 58 13 58`. Modulation: `at bar 17: key D major`.
Voicing: `piano.voicing = drop2`.

**Meter.** Additive meters `meter: 7/8 = 2+2+3`, written `cc cc ccc`.
Tuplets across beats: a number before brackets gives the beats they span,
`2[c d e]` (a half-note triplet). Polyrhythm follows from the same rule:
`bell = 4[c c c]` is three notes over four beats against drums in four.
Polymeter: `bell { meter: 3/4 }` inside a 4/4 piece. Metric modulation:
`at bar 9: tempo q = q.`.

**Brazilian feel.** `feel samba`, `feel maracatu`, `feel frevo`,
`feel baiao`, beside `feel swing 60%`; each feel is a map of micro-timing
offsets by position in the beat, and users can define their own.

**Voices and techniques.** `piano.right` and `piano.left`, as a pianist
thinks; `voice 1`, `voice 2` for other instruments. Pedal with the score's
signs: `pedal = | P _ _ * |`. Breath `,`, caesura `//`, octave shift as a
prefix: `8va: c4 e g`.

**Chance.** `s?` sometimes (half the time), `s?30%`, `{a|b}` one of two.

**Decided (15 October 2026):** staccato is `c4'`.

**Decided (15 October 2026):** see "Provisional decisions" below for the
choices made while implementing.

**Decided (15 October 2026):** chance uses the symbols (`?`, `{a|b}`); the
manual explains it in its own chapter. Background:
since chance is used constantly when playing live and `?` reads as
"maybe?") or musicians' words (`maybe c`, `one of c2 g1`). Chance means the
computer decides, a little at random, what to play each time round, so a
loop varies by itself the way a drummer never plays a bar quite the same:
`hh = cc cc c? cc` plays the third-beat eighth only some of the time,
`c?30%` three times in ten, and `bass = | {c2|g1} _ c2 _ |` starts each
repeat on either C or G.


## Provisional decisions (15 October 2026)

Implementing the language needed answers the manual left open. The user
approved these as provisional; each can be reopened, and the manual marks
them *Provisional*.

1. **Two notes in one beat need brackets.** `[d e]`, never `de`, because
   `eb` reads as E-flat. Rests and holds may sit next to a note (`-e4`,
   `c4_`). The checker answers `de` with "put them in brackets: `[d e]`".
2. **Everything loops over its own length.** A one-bar hi-hat, a two-bar bass
   and a four-bar progression loop independently, as a band's parts line up.
   With a pickup, the pickup is bar 0 and plays once; bar 1 is the first full
   bar. A line whose first bar is as long as the pickup starts in it; the
   other lines start at bar 1.
3. **A change written without `at bar` happens where the piece starts, or,
   while playing live, at the next bar line after it is written.** (First
   proposed as "only with `at bar` in a file"; changed because the editor
   evaluates the whole text on every edit, so a bare line has to mean "from
   when it appeared". The editor remembers when each such line first
   appeared.)
4. **A tempo ramp is linear in score beats**, as notation programs do it, so
   the position of every beat has a closed form (a logarithm) and notes land
   on their exact sample.
5. **`play` chooses, `add` layers.** `every 4 bars: play fill` replaces the
   current pattern in the fourth bar of every four; `every 8 bars, first: add
   crash` plays a pattern on top. This replaces `every 4 bars: drums fill` and
   `every 8 bars, first: crash`, which named a part and a sound where every
   other statement names a pattern.
6. **Chords sharing a bar must fall on the beats.** `| C G |` in 4/4 is two
   beats each; three chords in 4/4 are an error that asks for holds,
   `| Am _ F G |`.
7. **The drum symbol decides the sound**, whatever the line is called: c
   closed hi-hat, o open hi-hat, b bass drum, s snare, r ride, x crash, t high
   tom, m mid tom, f floor tom, k side stick (added on 15 October 2026, at the
   user's request: the kit was missing its toms and rim). Lines
   inside `drums { }` and lines with drum names (`hh`, `bd`, `sd`, `cr`, `rd`,
   `kick`, `snare`, `hat`, `ride`, `crash` and a few more) are drum lines.
8. **A fermata is `^`, twice the value, and every part waits for it.** How to
   give it another length (`fermata 3 beats`) stays open.
9. **`seed 7` and `seed: 7` both work.**

Smaller choices made along the way:

- **Voices by code** (15 October 2026): `bass: bass.slap -> reverb`. The
  catalogue lives in `crates/aratu/src/voices.rs`; the checker warns about an
  unknown code and names the closest one, and the editor's Sounds panel lists
  them all. Sampled voices are VCSL recordings (CC0) prepared by
  `web/scripts/samples.mjs`, with an SFZ file each for Manguebyte's sampler.
  The browser sounds stand in until Manguebyte's engine plays the same codes;
  the user prefers every voice and effect to come from Manguebyte.
- **The contract with Manguebyte's web engine** (agreed on 16 October 2026,
  Manguebyte aa9a07c, `crates/manguebyte-web/README.md`, ABI version 2): one
  32-byte record per event; byte 9 holds flags, bit 0 the accent (Aratu's
  `acc`). Drum keys follow General MIDI: b 36, s 38, k 37, c 42, o 46, x 49,
  r 51, t 50, m 47, f 43, and the flamenco golpe 88, the first key past every
  GM and GM2 percussion key. The kit's `voice.sfz` uses the same keys.
- `~` after a symbol is a roll (a tremolo on a note): strokes of an eighth of
  a beat through the hit's length, the hands alternating, growing into the
  next mark under a hairpin (15 October 2026, at the user's request).
- `.` inside a beat stands for `__`, so `c.c` is `c__c` and `[c4. d]` is
  `[c4 _ _ d]`.
- Inside brackets, glued symbols and spaces are the same level: `[-c4 d4]`
  has three parts. Brackets nest: `c[cc]`.
- A note before any octave is taken as octave 4, with a warning.
- A live level (`piano: ff`, `cresc to ff over 4 bars`, `fade out`) takes
  the part from its written dynamics to the mark it names, accents staying
  above. (Until 15 October 2026 it scaled the written marks against mf, so a
  part written in p and taken to ff ended near mp; the user heard no
  crescendo.)
- A hairpin with no later mark moves one step (mf to f) by the end of the
  line, with a warning.
- `section` holds parts and lines like the top of the piece and lasts as long
  as its longest line; the form loops. A block may sit on one line with `;`
  between statements: `pattern crash { cr = x - - - }`.
- Brazilian *cifra* spellings are read: `C7M`, `Bº`, `G7(b9)`, `Dm7(9)`.
- Keywords are English for now. **Open:** Portuguese keywords (`compasso:`,
  `andamento:`) beside the English ones.

## Long rests and silencing a part

**Decided (15 October 2026), chosen by the user from three proposals each:**

- `| - |`, a rest alone between bar lines, is a whole bar of rest in any
  meter, like the score's whole rest; `| - x8 |` is eight bars of rest, the
  multi-measure rest. The `x` already means "times" in `:| x4`, `verse x2`
  and `play groove x3`. (Also proposed: `| -8 |`, which reads as "minus
  eight", and a word, `| rest 8 |`.)
- `guitar: out` silences a part from the next bar line and `guitar: in`
  brings it back, as on a mixer; `all: out` silences everything. Both work
  with `at bar` and `every`. (Also proposed: the score's `tacet` and
  `tutti`, and no new words at all.)

## Playing a pattern once

**Decided (15 October 2026), chosen by the user from three proposals:**

- `play fill once` plays the pattern (or the phrase, `play fill x2, break
  once`) through one time, then the `play` before it goes on where it would
  have been: it kept counting its bars meanwhile, so a four-bar phrase does
  not lose its place. `add crash once` puts a pattern on top for its own
  length. It works with `now:` and `at bar`; with `every` a pattern already
  plays once each time round. Without `once`, `play` stays until another
  `play`, with or without `now:`. (Also proposed: leaving `play` as it was,
  so a single fill needs `now: play fill, groove x3` or deleting the line,
  which moves the phrase; and making every `now:` line a one-time gesture,
  which leaves no way to change the groove now and keep it.)
- The word is English like the other keywords; `uma vez` comes with the
  Portuguese keywords.

## What building it showed (15 October 2026)

Notes from implementing the language crate and the web editor, for
decisions still to make.

- **Bare changes need memory in the editor.** Because the editor compiles
  the whole text on every edit, a line such as `play fill` or
  `piano: cresc to ff over 4 bars` cannot mean "now" on its own: it would
  start again on every keystroke. The editor remembers, for each such line,
  the bar it first sounded from, and the scheduler takes those bars as
  input. Editing the line makes it a new line that starts at the next bar.
  The lines already written when playing starts keep bar 1, so the first
  edit does not restart them.
- **`now:` splits a bar between two versions of the piece.** The editor
  schedules whole bars a little ahead. When a new version brings a `now:`
  line it has not seen, the editor finds the next whole beat it has already
  scheduled, takes back what the old version scheduled from that beat on
  (the sounds and the parameter changes), and renders the rest of that bar
  from the new version, from that beat (`Options::from_beat`). For the
  scheduler the line is still anchored to a bar: the bar the beat falls in,
  so a `now: play fill` written during the second beat of bar 5 counts its
  loop from bar 5, and the fill's first beats, which were never heard, are
  left out. Parameters set at that bar line are set at the beat instead.
  Other new lines in the same edit, without `now:`, still wait for the next
  bar line; everything else edited with it comes in at the beat. If the next
  beat is the next bar line, the swap happens there, as for any edit.
- **A knob changes the sound at once and the text with it**, so the knob
  does not wait for the bar line: it sets the parameter on the engine and
  rewrites the number, and the next version of the piece agrees with it. A
  number set at a bar, and the tempo, only change the text.
- **Drum and line names.** With the symbol deciding the drum's sound, the
  line name (`hh`, `bd`) only names the line, so two lines can play the
  same drum. The list of names read as drum lines outside `drums { }` is in
  `crates/aratu/src/parse.rs`.
- **Chance never shifts with edits elsewhere.** Each line draws from its own
  stream, seeded by the piece's seed, the line's name, the bar and the
  symbol, so editing the bass does not change how the hi-hat improvises.
- **Open:** keywords in Portuguese; the full drum table; a fermata of a
  given length; tuplets across beats and additive meters (proposed above);
  how rubato chooses its phrase (today it bends inside each bar).

## Proposed: synthesizers, and a drawing for each effect (15 October 2026)

**Open, asked for by the user; the syntax is to be confirmed with them before
it is built.** In their words: the drums are there, but how do you make
synthesizers in Aratu? And besides the knobs, an equalizer should appear when
you call `equalizer`, and each effect called should be drawn in its own way.

**1. An electronic-music kit, and synthesizers the musician defines.** A
starting point that follows the rules already decided (numbers become knobs,
`->` is the signal flow):

```
synth lead {
  osc    = saw x3 detune 12 cents      // three detuned saws (unison)
  filter = lowpass 1200 Hz, res 0.3, env 0.6
  amp    = adsr 5 ms, 200 ms, 0.7, 300 ms
  lfo    = sine 5 Hz -> pitch 10 cents
}
lead  = | c4 e g c5 |
bass: acid                              // presets: acid (303-like), sub, reese, pad, pluck, stab, supersaw
drums: kit 808                          // kits: 808, 909, and our own
lead -> delay 3/16 -> reverb
```

The effects Manguebyte's engine has or is finishing: filters (low-pass,
high-pass, band-pass, a Moog-style ladder), delay, chorus, flanger, phaser,
distortion and saturation, compressor, gate, expander, limiter, reverb,
convolution, and sidechain ducking (the kick pushing the pad down, the pumping
of electronic music).

**2. A drawing for each effect, besides the knobs.** Writing `equalizer` (or
`eq`) draws the equalizer's curve with bands that can be dragged, and dragging
rewrites the numbers in the text, as the knobs do. Each effect has its own
drawing: a filter its response curve, an ADSR envelope its shape, an LFO its
wave, a compressor its transfer curve with the gain reduction live, a delay
its repeats in time, a reverb its decay, and level and spectrum meters where
they help.

From Manguebyte's side, the web engine will publish, with the parameters in
JSON, a description of each effect with a drawing kind (eq and its bands,
filter, adsr, lfo, compressor, delay, reverb) and what is needed to draw the
right curve (for example the frequency response computed by the engine
itself, so the drawing matches the sound). This comes with the sound-design
step, right after the web engine; Manguebyte will say when the format is
ready. Until then the editor can draw the curves from its own formulas and
switch later.

## The rhythm map (15 October 2026)

At the user's request the rhythm map is quantized and editable. Each bar is
drawn as a grid of equal steps, as fine as its rhythm needs (eighths,
sixteenths, triplets, up to 48 steps a beat), with thin stripes for the
steps and stronger ones for the beats; a choice of grid (auto, eighths,
sixteenths, triplets) refines it. Dragging a symbol moves it, clicking an
empty place adds one, clicking a symbol removes it, and the bar is written
back with the beat rules: each beat in as few parts as it needs, two notes
in a beat in brackets, a drum hit followed by a rest written as the hit
alone (a drum does not sustain). Notes moved get explicit octaves, so the
octave carried from the note before cannot change their pitch.

Not editable from the map: bars with a choice `{a|b}`, chord shares, bars
copied by `%` and bars written out from `- x8`. **Open:** dragging a note
up and down to change its pitch; moving a note over a bar line (today it is
cut at the bar's end); keeping the octave of the bar after an edited one when
it was carried over.

## Repetition, motifs, transformations, rows and lists (16 October 2026)

Agreed with the user and built as described below, with two changes:
`temas.next` became `temas.all` (the melodies in order) and `temas.random`
(a whole melody drawn each time round from the seed); on stage, buttons and
Alt+1…9 change a list reference in the text, and the side panel's Rows tab
shows each row's 12×12 matrix. Code in `crates/aratu/src/motifs.rs`, tests in
`crates/aratu/tests/motifs.rs`, lesson `book/*/learn/14-motifs.md`.

1. **Repeat a beat inside a bar**: `| [mi3 ré3 dó3 ré3]x4 |` is the group
   four times, each taking its own beat. `x` glued to `]` (or `}`, or to a
   motif name), never spaced: spaced `| - x8 |` already means eight bars of
   rest, and in drum lines `x` is the crash. Overflowing the bar gives the
   usual beat-count error.
2. **Motifs**: `motif riff = [mi3 ré3 dó3 ré3]` (beats, no bar lines; for
   several bars use a list). Used as a beat word: `| riff riff+1 riff+2
   riff+3 |`. `+n`/`-n` moves it n degrees in the key (`key:`, C major
   when none), a note outside the scale keeping its offset; `+nst` moves
   semitones. `riffx4` repeats it. A motif may use another, with a depth
   limit and an error on a loop. Spans point at the definition, so the
   editor lights the motif while it plays. Definitions may come anywhere:
   a pre-pass over the layout collects motifs, rows, lists and the first
   key before lines are parsed.
3. **Transformations on a motif**: `riff.inv` (chromatic inversion around
   its first note), `riff.retro` (its pitches in reverse order, same
   rhythm, as serial practice treats rows), `riff.ri` (retrograde
   inversion); they combine with transposition: `riff.ri+2`.
4. **Twelve-tone rows as vectors**: `row serie = 0 11 3 4 8 7 9 5 6 1 2 10`
   (pitch classes, or note names with or without octaves). Forms `P n`,
   `I n`, `R n`, `RI n`, relative: `P0` is the row as written, `Pn` n
   semitones up. A row gives pitches; a rhythm gives their places:
   `melodia = | o o [o o] o | o _ [o o] o | from serie.P0 octave 4`, each
   `o` taking the next pitch (cycling, as in isorhythm). `from [0 11 3 …]`
   takes an inline vector. A twelve-note row that repeats a pitch class
   gets a warning naming it. Later: the 12×12 matrix in the editor.
5. **Melody lists**: `list temas { … }`, one melody (with bar lines) per
   line; `melodia = temas.2` picks one by its number, counted from 1;
   `temas.all` plays them in order. Changing the index while playing
   comes in at the next bar, like any edit. Later: `temas.next` and
   `temas.random` with `every`, and keys 1–9 choosing the index in stage
   mode.

Implementation notes: a new module (context with motifs, rows, lists and
key; degree shift with the major or natural-minor scale; row forms;
placeholder `o` filled after parsing) threaded into `parse_music`, whose
current signature stays as a wrapper. New messages in pt/es/en: unknown
row, list index out of range, motif loop, motif with bar lines, row
repeating a pitch class. Tests, a manual section and a lesson in the three
languages.

## Manguebyte's engine plays samples and drum kits (16 October 2026)

At the user's request, part by part: Manguebyte's web engine (wave 5b,
commit 29000fd, built by `web/scripts/manguebyte.mjs` into
`web/public/manguebyte/`) plays the sampled voices (sampler parts loading
our `voice.sfz`), the acoustic kit (a sampler kit, whose missing keys such
as the golpe's 88 play Manguebyte's synthesized drums) and the analogue kit
`drums.kit` (its synthesized kit). Every other voice stays in the Web Audio
stand-in until Manguebyte has it. Each such part gets its own engine (one
AudioWorkletNode), whose output goes into the part's Web Audio chain, so
high-pass, low-pass, delay, reverb sends, volume and pan still apply while
Manguebyte's own effects (wave 5c) are not in. Events go as note on (with
the accent flag) and note off; a mid-bar swap sends Manguebyte's cancel,
and stop sends cancel and all notes off. Levels were measured in the
browser against the stand-in's. A switch in the Sounds panel turns
Manguebyte off (kept in the browser), and a browser that cannot run it
falls back to the stand-in by itself.

## Parameters that move (16 October 2026)

The user asked for effects to change gradually, the way a crescendo does,
over bars, beats or smaller lengths, going up and coming back. The writing
follows the tempo ramp already in the language (`tempo 120 -> 140 over 4
bars`):

- `bass.lowpass.cutoff = 300 Hz -> 4000 Hz over 4 bars` goes once and stays.
- `<->` in place of the arrow goes there and back, again and again.
- `back over 2 beats` gives the way back another length; `loop` starts
  again at the end (with no way back, a ramp).
- Lengths are `bars`, `beats`, `eighths` and `sixteenths`, counted in the
  meter where the motion starts; in 6/8 a beat is three eighths.

The motion follows the parameter's scale, the one its knob turns on:
frequencies and times by equal ratios, mixes and levels in a straight line.

A moving parameter is a command even without a time, so it is anchored
like any live line: from the start of the piece, or from the bar where it
was written while playing. Its live key is only the path it moves
(`bass.lowpass.cutoff = ->`), so turning one of its knobs, which rewrites a
number, changes the way without starting the motion over. `at bar 9:`
starts it there; `every 8 bars:` places it so it ends at the end of each
stretch, like a fill, and `every 8 bars, first:` starts it at the first bar
of each. A later change of the same parameter at a bar takes over.

The scheduler marks a point every sixteenth of a beat and one at each turn,
with the seconds since the point before (`glide`); the web engine moves the
sound towards each point over that time (`setTargetAtTime` with a third of
it as the time constant), which needs no earlier event to start from and
survives a mid-bar swap. A program lists its moving parameters, and while it
plays a new version of the text leaves them where they are instead of
setting them back to the written value. Both numbers get knobs; a second
needle on them shows where the parameter is now.

## Syntax review (16 October 2026)

A pass over the whole lexicon and grammar, compiling small pieces to see
what Aratu accepts. Three kinds of findings.

**Accepted but wrong, or told badly (fix first):**

- `at bar 3: melodia = | … |` is read as a second definition from bar 1
  (only the "appears twice" warning). Either a line may change at a bar, or
  this must be an error.
- Drum lines and parts by their Portuguese and Spanish names are not drums:
  `caixa = - s - s` is a note error, and worse, `bumbo = b - b -` and
  `chimbal = c c c c` play B4 and C4 with only an octave warning. `bateria`
  is not a drum part.
- `cp`, `clap` and `perc` are drum line names, but there are no symbols for
  them: `cp = c - c -` plays the closed hat.
- Misleading messages: an unknown header (`andamento: 120`, `tempp: 120`)
  says a name is missing after `->`; `riff.invert` says `riff` is not a
  note; `every 2 beats` mentions `over 4 bars`; typos of keywords (`ply`,
  `patern`) and parameters get no "did you mean", which voices already have.

**The same idea written differently in different places:**

- Inversion and retrograde: `.inv .retro .ri` on motifs, `.invert
  .retrograde` on lines, `I R RI` on rows; each rejects the others.
- `[…]4x` is accepted, `play groove 3x` and `form: a 3x` are not.
- Parameter motions take bars, beats, eighths and sixteenths; `cresc`,
  `fade`, `rit`, `accel` and tempo ramps take bars only.
- Times are only `at bar N`: no beat (`at bar 9 beat 3`), no ranges
  (`from bar 9 to 16`), no `every 2 beats`.
- Notes take solfège, chord symbols do not (`Dó`, `Rém`, `Sol7`); `N.C.`,
  `C6/9` and `alt` chords are unknown (a rest `-` stands for N.C.).
- Keywords are English only, while notes, keys and messages take
  Portuguese and Spanish. Open: accept `compasso:`, `andamento:`, `tom:` and
  the like as synonyms, or keep English and only explain better.

**Not yet writable (most already proposed above, in "Proposal for what is
still missing"):** continuing a long line on the next line; tuplets across
beats (`2[c d e]`); marcato `!` (tried by the user), tenuto, slurs (the
proposed `~` is now the roll); ghost notes `(s)`, flams, clap, cowbell and
pedal hat; Brazilian percussion lines with their own strokes (pandeiro,
zabumba, triangle, alfaia, gonguê, agogô, surdo, tamborim); a fermata's
length; additive meters and polymeter; Roman numerals and arpeggio lines;
`feel samba`, `feel maracatu`, `feel frevo`; techniques by word
(`:trill`, `:gliss`, `:bend`, `Am:arp`); hands, pedal and 8va; a choice
between fragments longer than a beat.

**To call the syntax finished:** a formal grammar (EBNF) as the single
reference, tests that cover each rule, and the editor's highlighting taken
from the same word lists.

**Done the same day, the first two groups of the review:** Portuguese and
Spanish drum names and `bateria`; `p` for a hand clap (played by the
stand-in until Manguebyte has one); "did you mean" for headers said in
Portuguese or Spanish or misspelt, keywords, parameters, motif forms and
list picks, and a part told nothing it understands; `at bar 9: melody = …`
changes the line from bar 9 from its own start, and `from bar 9 to 16:`
for those bars only; one set of names for inversion and retrograde on
motifs, rows and lines (`inv`/`invert`/`I`, `retro`/`retrograde`/`R`,
`ri`/`RI`), with `ri` and `transpose 3st` on lines; `3x` in `play` and
`form`; beats, eighths, sixteenths and fractions of bars for every `over`;
solfège chord roots, `N.C.`, `6/9` and `alt`; `at bar 9 beat 3:` for any
command but meter and key (the bar is laid out in stretches cut at such
beats, and a sudden tempo change is a step at its beat), and
`from bar 9 to 16:` for any command but tempo, meter and key, after which
what held before comes back (a parameter goes back to an earlier value
written at a bar, or to the value its part is set up with). Keywords stay
English; the open question of Portuguese synonyms is still open.

## Keywords in three languages, and the third group of the review (16 October 2026)

The user asked for English, Portuguese and Spanish all to be accepted.
`crates/aratu/src/words.rs` holds, for each keyword, the Portuguese and
Spanish words that stand for it, folded (lower case, no accents); the
cursor's `keyword` and every place that compares words ask it. A word may
stand for different keywords in different places (`compasso:` the meter,
`no compasso 9` the bar, `tempo 3` after a bar number the beat). Short
words that are also notes (`do`, `de`, `a`) are only read where nothing
else could be meant; a row's `from` is `from`, `desde`, `com` or `con`,
since `de` and `do` are notes. The editor lights the longer words only.
A test plays one piece written in the three languages and compares every
event. A drum part answers to its name in any language.

Then the third group, the things that could not be written:

- A line starting with a bar line goes on with the line of music above
  (not inside a list, where each line is a melody); the two bar lines
  around the line break are one, and a comment between is left out.
- A beat may be longer than one: `2[c d e]` (a tuplet across two beats)
  and additive meters, `meter: 7/8 = 2+2+3`, where a bar is written one
  word per group or one per unit and the tempo counts units.
- `s!` marcato, `(s)` ghost notes, `g4^3` a fermata three times as long.
- Roman numerals in chord lines (`I vi IV V7`, `vii°`, `bVII`, `V7/V`),
  from the key at the start of the piece; `Am:arp` rolls a chord, as does
  `c4+e4+g4:arp`.
- Brazilian percussion lines named after the instrument, each with its
  strokes (pandeiro, zabumba, triângulo, agogô, surdo, tamborim, alfaia,
  gonguê, ganzá, cuíca, and the cajón); `surdo` is now the samba surdo,
  and the kit's floor tom stays `f`. The stand-in synthesizes them;
  VCSL has agogô, cajón, claps, triangles and shakers, and the user
  offered to record the rest for Manguebyte.

Still to do from the review: `feel samba`, `feel maracatu`, `feel frevo`
(they need measured micro-timing, not guesses), techniques by word
(`:trill`, `:gliss`, `:bend`, which need the engine), hands and pedal, and
a choice between fragments longer than a beat.

## Manguebyte plays almost everything

Manguebyte's web engine (commit 4bf2b50) grew from a sampler and an
analogue kit to ten instruments and a fourteen-stage effect chain per
part, with a master bus (shared reverb, glue compressor, true-peak
limiter). Aratu now runs one engine with a numbered part per Aratu part,
and maps every voice in the Sounds panel to one of those instruments:
guitars and fingered basses to the plucked string, the electric piano
and the bell to FM, the organ to the drawbar organ with its rotating
speaker, the 808 to the analogue kit and the kick bass, the acid bass to
the acid voice, every `synth.*` to the subtractive synth with its knobs.
Levels were measured voice by voice and calibrated with a gain per voice,
so that a part at volume 1 sits near the others. Only the Brazilian
percussion and the golpe stay in the stand-in, until there are samples.

The parameter table now holds Manguebyte's ids, ranges, units and
defaults, so a knob means the same in both. Volume becomes the part's
gain in dB, `reverb.mix` the send to the shared reverb. A part's chain
lists effects in any order; the engine runs them in its fixed order.

For the whole piece: a number with no part was already for every part;
a chain written for `all` (`todos`) now adds its effects to every part
after its own, and `master.*` reaches the master bus. Playing and the
previews wait (up to four seconds) for Manguebyte's parts to be ready,
so the first notes are never the stand-in's.

## The course grows with the language

The language had grown faster than the course: additive meters, tuplets,
Brazilian percussion, Roman numerals, articulation, motions, the timeline
words, global effects and the master were in the manual as rows and
paragraphs, and some (swing, rubato, sections and form, transformations)
in no lesson at all. A student meets the language through the course, so
the course was rebuilt around it, in 24 lessons that follow a music
curriculum: rhythm (bars, dividing, drums, rests, compound and additive
meters, Brazilian percussion), notes (melodies, rhythm in melodies and long
lines, chords, harmony by degree), expression (dynamics and articulation,
repeats, sections and form, motifs and transformations, tempo, swing and
rubato), playing live (patterns, the timeline, chance) and sound (voices
and effects, numbers that move, mixing), ending in a maracatu project
written with real percussion lines, sections, dynamics and a mix.

Exercises can now be checked for when the notes come (`timing=1`: tempo,
swing, rubato, fermatas) and for how they sound (`sound=1`: voices, effects,
numbers, numbers set while playing or moving), so the lessons on sound and
expression have exercises too. While doing this, the checker was found to
index a table of six drum names, so a missing tom, clap or percussion
stroke panicked; every sound now has a name.

The manual was reordered to follow the course, one chapter per subject
instead of a grab-bag chapter 9, and a test (`every_feature_is_taught_in_
every_language`) lists the features of the language and fails when one of
them appears in no lesson's code, in any of the three languages. A new
feature gets a line in that list, and a lesson.

## A drum kit recorded for Aratu (16 October 2026)

Alesson Queiroz recorded a snare, a crash and a whole groove; Manguebyte's
session cut them into 22 hits (round robins, and three velocity layers on
the snare), mapped them to General MIDI keys in an SFZ file and dedicated
them to the public domain (CC0 1.0). Aratu keeps the folder as it came in
`web/public/samples/drums.alesson/`, with its README translated into
English, as the voice `drums.alesson`: a sampler kit on Manguebyte, whose
keys without a sample (hi-hats, ride, toms) play Manguebyte's synthesized
drums. Its level matches the acoustic kit's at the same gain. The stand-in
plays one take each of kick, snare and crash and the analogue kit for the
rest. `web/scripts/samples.mjs` now starts over only the VCSL folders it
makes, keeps this one and credits it in `SOURCES.md`.

## Ornaments, grace notes, flams and drags (16 October 2026)

Proposed in this file's "Proposal for what is still missing" and approved
by the user: a technique is a word after a colon, like `Am:arp`, and the
small note before is a backtick.

- `c5:tr` (also `:trill`, `:trinado`, `:trino`) trills with the note above
  in the key, every eighth of a beat as a roll does, an odd number of
  strokes so it starts and ends on the note; `:tr#` and `:trb` raise or
  lower the note above, as the accidental over a score's tr.
- `c5:mord` (`:mordent`, `:mordente`) plays the note, the one above and the
  note held, an eighth of a beat each, or a third of a short note;
  `c5:mordi` the one below. The neighbour follows `key:` and its changes.
- A backtick before a note makes a grace note: no beat of its own, played
  60 ms before the note it leads into, softer. Several may come in a row,
  glued or not, and over a bar line. On a drum line the backticks count
  strokes of the same drum, 30 ms apart and softer: `` `s `` a flam,
  ``` ``s ``` a drag. Events carry `grace` (its place before its note) so
  exercises tell a flam from a single stroke.
- In motifs, grace notes move with transposition, degrees and inversion,
  and keep their distance to their note when the motif goes backwards.

Still to come: glissando, slide, bend and vibrato (`:gliss`, `:slide`,
`:bend+2`, `:vib`), which move a note's pitch while it sounds and need
Manguebyte's engine and its event record to carry that. The roll `~` stays
strokes of an eighth of a beat; the user's recording of a buzz roll
(strokes every 25 to 50 ms, with edit cuts) could not be cut into hits, and
a clean recording would let `~` play it as a loop.

## A sound plays only once it has been downloaded

Playing used to wait up to four seconds for Manguebyte's parts and then
start anyway, on the stand-in's synthesized voices; a sampled kit played
synthesized drums while its samples came; a voice changed while playing
was heard on a stand-in until it arrived. That let a piece be heard with
sounds that were not its own. Now:

- A part sounds only with a voice that has arrived. Playing (the editor,
  the book's examples, the Sounds panel) waits, with no time limit of its
  own, until every part has its voice, and a notice at the bottom of every
  view says which voices are downloading.
- A voice changed while the music plays is made in a Manguebyte part of
  its own; the voice before it goes on sounding until the new one is
  ready, then hands over. A new part waits in silence.
- The stand-in is only a fallback for a download that failed (an HTTP
  error, a network failure, or no answer in 60 seconds) or for a browser
  where Manguebyte cannot run. The notice then says which sound, why, and
  what plays instead: the stand-in's own copy of the samples, or a
  synthesized voice like it. Manguebyte switched off in the Sounds panel
  is a choice, not a failure, and is not reported.

## Stage gestures and ready-made grooves

Pattern languages make live coding quick with functions over patterns.
Aratu takes another road, the performer's: the words are the gestures of a
set. `breakdown` takes the drums, the percussion and the bass out; `build
over 8 bars` plays a snare roll that doubles its speed as it grows louder
while a highpass rises on every part; `drop` brings everything back on a
crash; `solo bass` leaves one part. They are commands like `out` and `in`,
so `now:`, `at bar` and `from bar … to …` work with them, and they are
taught in the live lesson with exercises the checker hears.

`groove house` (`levada`, `ritmo`) writes the lines of a ready-made beat,
read from the groove's own Aratu text, so a performer starts from a style
and changes it line by line: a line written with the same name, in the same
part, takes the groove's line's place, without the warning a repeated line
gets. The groove's sounds light the word that wrote them. The grooves are
the common shapes of each style in 4/4, Brazilian ones included (samba,
baião, maracatu, bossa, funk carioca).

In the editor, Ctrl+/ comments lines out, Alt+M writes or removes
`part: out` for the part of the cursor's line, and Alt+S writes or removes
`solo part`. The shortcuts write the command in the text instead of acting
on the sound directly, so the change lands at the next bar line like any
edit, and a shared link keeps it.

A build's highpass reaches parts whose chain names no highpass: the browser
engine switches Manguebyte's highpass on for a part the first time a
highpass value arrives for it, starting from the value the part is set up
with.
## Quick tools for playing live (17 October 2026)

Set beside Strudel and TidalCycles, Aratu won on notation and teaching and
lost on the small generators that make a pattern language fun to play:
Euclidean rhythms, an arpeggiator, sidechain, `fast` and `slow`, an echo.
Each now has a form that follows the rules already decided, so a musician
reads it as a score word and a live coder finds what they expect.

- **Euclidean rhythms, `b(3,8)`.** A symbol and, in parentheses, the hits
  and the steps, Bjorklund's spreading (Toussaint's Euclidean rhythms):
  `(3,8)` is the tresillo, `(5,8)` the cinquillo, `(7,12)` a West African
  bell. The beat rules decide its length, with no new rule: alone in its
  bar it fills the bar in any meter, as `| - |` does; beside other beats it
  is one beat divided in its steps; `2[b(3,8)]` spans two beats. A third
  number turns it later by that many steps, the way `rotate` turns a line,
  so the language has one direction of turning; Tidal's `(3,8,2)` turns the
  other way, starting two steps into the pattern, and gives another
  rotation of the same necklace. Marks after the symbol count for every hit
  (`S(2,4)`, `c(5,8)?`), and it works on drums, percussion strokes, strums
  and notes (`c2(3,8)`). Spaces inside the parentheses are allowed;
  `b(3,8)x2` repeats it like a bracket. The rhythm map does not redraw it,
  since its hits are written once.
- **Chance on a hit written once and played many times** (a Euclidean
  rhythm, but also `[c?]x4` and a motif used twice in a bar) was drawn once
  for all of them, so they all played or none did. Each time the same hit
  comes round in a bar now draws anew; the first draws exactly as before, so
  no piece written until now changes what it improvises.
- **The arpeggiator, `arp = up 16ths`.** A line like the strum, beside a
  `chords` line, so the chords change on their own and one word changes how
  they are played: `up`, `down`, `updown` (or `up and down`), `random`; the
  steps `8ths`, `16ths`, `32nds`, `triplets`, `beats` (sixteenths when not
  said), and `2 octaves`. The steps follow the meter of the bar they play
  in (a sixteenth in 6/8 is a sixth of a beat), so the line has no beats of
  its own to count. As under a strum, the chords then sound only through
  it. Each chord starts again from its lowest note, and the notes are the
  chord's from the third octave, where the keyboard chord sits; `.transpose`
  moves them. A line called `arp` is an arpeggiator only when its music
  starts with a way, so the melodies already called `arp` in the examples
  stay melodies. In Portuguese `arpejo = sobe e desce 8ths`, in Spanish
  `arpegio = sube y baja corcheas`. Still proposed: chord-tone numbers with
  the beat rules, `arp = 1535 1535`, for patterns an arpeggiator's ways do
  not give (an Alberti bass).
- **Ducking, `pad: duck by kick 70% over 1 beat`.** A part command, like
  `out` and `cresc`, so it takes `at bar`, `from bar … to …`, `every` and
  `now:`. The scheduler turns each hit of the source into volume points on
  the part: down by the amount at the hit, then back over the length along
  `1 - a(1 - t)²` (quick at first, landing softly), a point every sixteenth
  of a beat with `glide`, as moving parameters do, and the written volume
  again at the end; a new hit before the way back ends starts again from
  the bottom. The volume it comes back to is the part's as written (`volume
  =`, or set at a bar). The source is a part, a line, or a drum by its name
  in any language (`kick`, `bumbo`, `bombo`; `snare`, `clap`, `hat`) from
  whatever line plays it, since a producer means the kick, not the line
  called `bd`; `all: duck by kick` ducks every other part. The defaults,
  70% and a beat, are the pumping of house music. `sidechain` is the
  studio's word in all three languages; `abaixa com o bumbo` and `agacha
  con el bombo` read as Portuguese and Spanish. Manguebyte lists sidechain
  ducking among its effects; when it is in, the same line can drive it and
  the points can go.
- **`hh.fast 2`, `bass.slow 2`.** Verbs like `rotate`, on a line, a part or
  a pattern. Whole numbers only, so every bar of the line lands on a bar
  line; they multiply, `augment` being `slow 2` and `diminish` `fast 2`, so
  `fast 2` and `slow 2` cancel. The scheduler fits any speed: each bar plays
  the stretch of the line's bars it covers.
- **`lead.echo 1 eighth x3`.** Each sound again that much later, each echo
  at 60% of the one before, over bar lines; the length is written as after
  `over`, and `x3` counts the echoes as `play groove x3` counts the times.
  Tidal's `off` (a shifted copy, often transposed) is this with one echo;
  a transposed echo is left for later.

## Melodies by degree, and scenes

A number in a melody line is a degree of the piece's first key, as many
musicians sing a tune to learn it ("one, three, five"): `1` is the tonic
in octave 4 and `8` an octave higher, the accidental comes after the number
(`3b`, `4#`, where a note's `b3` would be the note B), and a comma goes an
octave down (`5,`, as in ABC notation; the apostrophe is staccato already).
The same tune moves to another key by changing `key:` alone, which is what
a singer's transposition needs.

Scenes are eight places in the editor that keep the whole text of the piece
and bring it back with a click or Ctrl+Shift+1 to 8. A scene is the text,
not a sound: brought back while playing, it lands at the next bar line like
any edit, and Ctrl+Z undoes it, so nothing new had to be taught to the
player. They are kept in the browser; sections and patterns remain the way
to write an arrangement into the piece itself.

## The page as a score

The editor's look comes from engraved music, so it reads as a place for
music rather than a generic web tool. The scenes are boxed like a score's
rehearsal marks. The bar count, the tempo and the stacked meter
(6 over 8) sit in a dark display in the transport, set in Gloock, a face
cut like an engraver's. A line crosses the display in the time of one bar,
so a change can be timed to the bar line without counting. The colours
stayed. The text and the code are set in Atkinson Hyperlegible, which the
Braille Institute drew so that letters easily confused (I, l and 1, O and
0) stay apart. That matters in a classroom and in code. The faces come from
Google Fonts and are not kept in the repository. Without them the page
falls back to the system's serif, sans and mono.

The stage is a full-screen sheet of code under a rail that always shows the
bar, the beats and the tempo, and the bar's line along its foot. The
controls on the rail fade while the mouse rests, and stay on a touch screen,
which has no resting mouse. A problem in the piece shows at the foot,
never over the line being written. On a phone the stage has one column and
its own letter size, and the button that leaves it stays in reach.

In two columns each column scrolls on its own. The right one starts where
the left one ends and keeps to it while the piece is typed in the left.
Once either is scrolled by hand, or the cursor moves the right one, each
stays where it was put until the letters change size, the window does, or
the stage opens again. Linked scrolling moved the line the musician was
reading. Nothing is put under a phone's camera, round corners or home bar
(the safe-area insets), and a phone lying down counts as a phone.

## Following the music, and seeing it

**Follow.** While the piece plays, the screen keeps the code that sounds in
sight: of the notes lit at once, it goes to the stretch with the most of
them, and only when they are out of sight in both columns. Moving
parameters (a sidechain written as a volume) light every beat and are left
out, or the screen would sit on the mix settings. It waits 2.5 s after the
musician types, clicks or scrolls. In Play the page scrolls, so the
transport stays at the top under the header.

**Drawings under a line.** `bass.wave` and `arp.roll`, like Strudel's
`._scope()` and `._punchcard()`, put a drawing under the line they are
written on: an oscilloscope of the part, or its notes passing under a
playhead. They are statements of the language, so they travel with the
piece and are written where the musician wants to see them; they change
nothing that sounds. Manguebyte renders every part inside one engine and
hands over the mix, so a part's own sound cannot be measured: the wave is
drawn from the part's notes (pitch, velocity, length, a drum's kind), held
on its lowest note, with a gain that follows the part's level. When
Manguebyte gives each part's output, the drawing can read it instead. The
display in the transport draws the real sound of the whole piece, as a wave
or, clicked, as frequency bars from 30 Hz to 16 kHz.

**The rhythm map as a timeline.** In Play the map shows the piece in time,
as a DAW shows an arrangement: a column per bar in the order they sound,
the section over the bar it starts, a row per line wherever it is written
(`intro.drums.bd` and `drop.drums.bd` share the row `drums.bd`), and in each
bar only what sounds there. The written bar a cell shows is the one its
sounds come from, so editing a cell rewrites that bar, and every bar that
plays it. A piece that comes round (a form played again, a loop) is drawn
once round: the bars are compared by what sounds at which beat. A playhead
crosses the map and turns it a page at a time, unless it was just scrolled
by hand. The book's small grids keep one time round of each line.

## The equalizer and the tube, seen

Beside `eq`, `tube`, `drive`, `lowpass` and `highpass` in a chain the
editor draws the effect's curve from the part's numbers, worked out in the
page (RBJ biquads for the equalizer's shelves and peak and for the
filters, the transfer curve for the drive and the tube), so it is there
before anything plays and follows the knobs. Manguebyte's `effectCurve`
gives the same curves from the engine, but only for a part it has made.
The equalizer's curve opens into a larger one with its three bands to
drag: the numbers are rewritten where they are written, or written under
the chain when they are not, so the piece keeps what was done.

`tube` (`valvula`) is Manguebyte's drive set up as a valve: its smooth tanh
curve, 8 dB of gain and the level brought 4 dB down, with `tube.drive`,
`tube.output` and `tube.mix` as the drive's own numbers under other names.
Manguebyte's curves are symmetric, so the tube has no even harmonics yet;
an asymmetric curve with a bias, as a triode has, would be Manguebyte's to
add. A chain names the tube or the drive, not both: they are one stage.

On a phone the tabs go to the foot of the screen, under the thumb. Long
lines wrap. The course's contents fold into a bar that names the page you
are on.

## Recorded voices at the pitch they sound

Many VCSL folders name their files an octave below the pitch they sound: a
file called C4 sounds C5, 523 Hz. Twelve of the recorded voices played an
octave above what was written: the upright piano, the harpsichord, the
marimba, vibraphone, xylophone and glockenspiel, the tubular bells, the
kalimba, the harmonica, the alto recorder, the tenor saxophone and the
pipe organ. The grand piano and the harp are named right. The organ's loud
registration has a weaker stop at the named pitch under its main one, an
octave up, as a 16' under an 8'; the quiet one is at the octave alone.

The pitch was measured, not guessed from conventions: an autocorrelation
(YIN) for the strings, winds and keyboards, and, for the bars and the bells,
whose partials are not harmonics, the strike note by subharmonic summation
(Hermes 1988), which hears the grand piano at its names and the upright an
octave above them. `samples.mjs` now maps each voice by a `shift` (12 semitones) and
measures every voice as it makes it: a layer whose median is more than a
semitone from its notes stops the script, so a source named off cannot come
in unnoticed. (A semitone, not less: the harpsichord is tuned about 40
cents under A 440.) The autocorrelation is not used to decide: under the
organ's main stop it finds the weaker one an octave below in half the notes. The pitches heard go into each voice's
`index.json`, and `samples-smoke.mjs` checks them in CI.

The same measure showed that several sources were tuned to A 430: the
harmonica, the harpsichord, the organ, the recorder and the saxophone sound
40 cents under the A 440 of the pianos and of every synthesized voice, and
the xylophone 25. A voice is tuned back to A 440 (`tune` in its SFZ, which
Manguebyte's sampler reads, and in its index.json, which the stand-in
reads) when every layer agrees on how far off it is and was heard steadily.
The glockenspiel and the bells are left as they are: their layers disagree
by more than a recorded instrument can, or a soft layer was heard here and
there, which is the measure, not the instruments. The lowest bell, named
C3, is left out of the voice: in both layers its strike note is heard about
a fourth above it, and the E above plays it instead.

`scripts/voices.mjs` now hears the loud note it plays on Manguebyte and
fails when it is more than a semitone from its key: before this change the
twelve voices played their middle C at 71.6 to 72.4, now within half a
semitone of 60.

Every voice sounds the note written, as a sampler's keys do. A xylophone or
a glockenspiel part copied from a score, which writes them one or two
octaves below their sound, is written here as it sounds.

## Drum machines, the poly synth and modelled instruments (18 October 2026)

Manguebyte's wave 5e (commit a1f3694) added six instruments, all
loudness-normalized to the same level, so no gain per voice is needed for
them: a drum machine with ten kits, a polyphonic synthesizer with 68
presets, modelled bars, bowed strings, winds and a choir. Aratu names them
by family: `drums.909`, `drums.606`, `drums.cr78`, `drums.trap`,
`drums.house`, `drums.techno`, `drums.dnb`, `drums.lofi` and
`drums.modeled` (and `drums.808`, which moves from the analogue kit to the
drum machine's 808); `poly.<preset>` with the preset's own name;
`mallets.celesta` and `mallets.steelpan`; `strings.violin`, `.viola`,
`.cello`, `.bass`, `.section` and the three pizzicati; `flute`,
`clarinet`, `sax`, `trumpet`, `trombone`; `choir.aah`, `choir.ooh` and
`voice.solo`. Two families are new in the Sounds panel, bowed strings and
voices. The drum names are the same in every kit, with the clap and the
shaker on the drum machine's own keys.

The poly synth and the choir cost the most processor time, so the
examples use at most two `poly.*` parts each. The examples moved to the new
sounds where a style asks for them (a 909 for trance and electro house, the
drum-and-bass kit and a reese, a whistle lead and a Moog bass for G-funk,
a string section under the waltz and the chillout melody, now on a flute),
and a new one, `chamber`, plays a flute, a clarinet, a string trio and a
choir.

## A part's real wave, and the tube's own curve (18 October 2026)

Manguebyte's wave 5f (commit 1eb07a3) keeps each part's last 4 096 frames
after its effects, gain and pan, and its levels (`partScope`,
`partLevels`). `bass.wave` now draws that: the engine reads the part's
scope (from shared memory when the page is cross-origin isolated, by a
message otherwise, one read in flight per part), averages the channels and
holds the wave on the newest rising zero crossing that leaves room for
about three cycles of the lowest sounding note. A drum line names part of
a kit that sounds as one part, and a part the stand-in plays has no scope,
so both are still drawn from their notes; so is everything when the module
has no scopes (it rejects, and the editor stops asking).

The tube is now the drive's own tube curve, shape 4:
`3/4 (tanh(1.5x + ln(2)/2) - 1/3)`, a tanh biased a third of the way up,
so the top of the wave flattens before the bottom and it gains even
harmonics, with unity slope at rest and a 5 Hz high-pass after it for the
offset. The curve drawn beside `tube` is the same function, and
`drive.shape = 4` gives it to a plain drive. It has no oversampling, so
much drive on high notes aliases, as the other curves do.

## Brazilian percussion on Manguebyte's drum machine (19 October 2026)

Manguebyte (commit 61cde87) plays Aratu's percussion keys on every
`drum_kit` preset, by physical modelling and at one level on every kit:
the pandeiro, zabumba, triangle, agogô, surdo, tamborim, alfaia, gonguê,
ganzá, cuíca and cajón (keys 67 to 103), the hand clap (39) and the
guitar's golpe (88). The event names Aratu gives these strokes were
already Manguebyte's key names, so the editor looks them up in one table.

A part whose own sound is a drum machine plays them itself. Any other
part that plays them (`Part::plays_percussion`: a percussion line, a strum
line for its golpe, or a clap in a drum line; `percussion` in the parts'
JSON) gets a second Manguebyte part beside its own, a `drum_kit` with the
part's effects and numbers, made when the part is set up, so the first
stroke already sounds there. Only the strokes the part's own kit has no key
for go to it. While that part is being made, or when Manguebyte cannot run,
the stand-in plays them as before; nothing else plays in the stand-in now
but a recorded voice whose download failed, or everything when Manguebyte
is off.

## Playing in a DAW (19 October 2026)

Manguebyte's Aratu Bridge plugin (CLAP, VST 3, AU) runs `manguebyte-web`
natively on a DAW track and takes, over a WebSocket on 127.0.0.1, what the
page would give its own engine. `bridge.js` is the same API as
`engine.js`, so `Engine.useDaw(port)` only swaps the engine: every part is
made again in it, the browser's own output is turned down to nothing (a
stand-in voice heard locally would be out of time with the DAW), and
`useDaw(null)` comes back.

The bridge is given the page's audio clock (`clock: ctx.currentTime`), so
the player schedules exactly as it does in the browser and the bridge turns
each time into a beat on the DAW's timeline at the DAW's tempo. Two clocks
on two devices drift apart, so each bar line the player schedules is put
back on the DAW: the piece's seconds since its first bar, at the DAW's
tempo, from the beat the first bar fell on (`anchorDaw`, `lockedTime`).
Against a fake plugin that plays a transport on another process's clock,
26 seconds of playing kept every bar within -0.027 and +0.007 beats of its
DAW beat, where without the lock it drifted 0.012 beats every 8. While the
DAW loops the lock is off: the piece goes on in its own time, and the
bridge sends what falls past the loop's end to the next lap.

The DAW leads (`daw.ts`): its play starts the piece on its next bar line at
least 0.4 s ahead, a jump of its cursor starts it again there (the events
the bridge sends again after the jump are dropped by the stop's cancel),
its stop stops it, and its tempo is written in the piece's `tempo:` line as
the knob would write it, once it has settled for 0.3 s. Scopes and levels
are not available over the bridge; `partWave` falls back to the notes when
the read rejects. Not tried yet: a real DAW from aratu.live (the plugin was
tried by Manguebyte in REAPER from a page on 127.0.0.1), Chrome's local
network permission prompt, and Safari's rules for `ws://` from `https://`.

## The account is MusiMind's (25 October 2026)

MusiMind already keeps Aratu pieces (its tables `aplicacoes.tb_obra_aratu`
and `tb_obra_aratu_versao`, its RPCs `aratu_*` and the routes under
`/api/aratu/obras`, with versions, moderation and a 64 KB cap), for the
Aratu inside it. So the editor's account is a MusiMind account, and no
database of Aratu's own was made: `account.ts` speaks MusiMind's auth
(`/api/auth/login`, `register`, `refresh`, `logout`) and those routes,
and `pieces.ts` is the button and its panel. The tokens come in the body,
not in cookies, so the same code works beside MusiMind or across origins.
The access token lasts minutes; a 401 trades the refresh token for a new
pair once (one trade at a time, since a refresh token is good once) and
asks again.

Signing up asks what MusiMind's `/auth/register` requires: the terms
accepted and the date of birth, and under 18 a guardian's name and e-mail
(the LGPD's article 14), shown only when the date says so.

The piece in the editor is the account's only once asked ("Keep it in my
account"), and then a draft is saved 1.2 s after the typing stops and a
version when asked. Putting an example, a shared link or a book's piece in
the editor detaches it first, so nothing is saved over the account's
piece. Before a restore, a pending draft is saved, so MusiMind's restore,
which first keeps what is saved as a version, keeps what the editor had.

The API is looked for under `api` beside the page (`aratu.api` in this
browser's storage points elsewhere, to try a copy): the button shows only
when `/api/auth/me` answers in JSON, so the copy on GitHub Pages shows no
account until aratu.live is served beside MusiMind's API. Tried against a
fake API that follows the routes' contracts (sign up as a minor, keep,
autosave, an expired token renewed, versions and a restore, an example
detaching, open, rename, a wrong password, sign out and in, delete); not
yet against MusiMind itself.

## Manguebyte 0.2.0 in the browser (28 November 2026)

The vendored engine went from 61cde87 (0.1.0, 19 October) to 44da4f1, 235
commits on. Only the interface of the browser engine, the `manguebyte-web`
crate, is the same: its JavaScript, parameters, instruments, presets and
effects, so Aratu's types for it stand, and the crate itself changed in
two mixing loops, now vectorised. The crates under it changed a great deal,
and the sound can differ a little from before. The sampler has a new
envelope, packed samples and `gain_with`; the instruments go through
`Tuning::key_pitch` (the default tuning is the same by the changelog's
account, not by a listening test of ours); and the order of some sums, such
as a gain ramp's, changes the last bits. Nobody has yet heard the example
pieces on the old and the new module side by side, and that comes before the
change is merged.

What the crates under it gained (tunings, many new effects, sampler filters
and controller modulation) has no way in from JavaScript yet; the sampled
voices use none of the new SFZ opcodes. The module is still built without
`simd128`.

The machine this was done on has neither Node.js nor the wasm target, so
`.github/workflows/engine.yml` does it for a pull request that changes the
engine: it smoke-tests the committed folder, builds the pinned commit with a
fixed Rust version and keeps the build as an artifact to commit, runs the
engine's own JavaScript tests and the smoke test on the build, and fails if
the committed folder is not that build byte for byte. The compiler is fixed
because a Rust release changes the module's bytes: moving it, or the pin of
the engine, means committing the new build. `web/scripts/engine-smoke.mjs`,
part of `npm run smoke`, plays the committed module through the same
`engine.js` and `worklet.js` the editor loads and checks it against the
editor's voice tables and the language's parameter table, with the
conversions the editor applies (decibels, seconds, the master's lift). The
engine's module is now part of the page's version stamp.

The same workflow also hears the change: `web/scripts/engine-compare.mjs`
compiles five of the examples, plays their first eight bars into the engine
on the base branch and into the one in the pull request, the way the editor
plays them (the parts, their effects and numbers, the notes, the drums, the
moving parameters, the tempo), and writes peak, RMS and the largest
difference between samples in the job's summary, with both renders as WAV
files kept for two weeks. It fails if a piece goes silent or its RMS moves
by more than a decibel; the last bits are reported, not judged. It is a
check for a person to listen with, not a replacement.

## Tunings and eight more effects (3 December 2026)

Manguebyte's browser engine of revision 1 (Manguebyte #61, 711ed45) plays
eight more effects and tunings, and moves a sampler's controllers. Aratu
takes the first two.

**The effects** are names in a chain like the others, with their numbers
in the parameter table at Manguebyte's ranges: `formant` (`formante`),
`tape` (`fita`, `cinta`), `ringmod`, `freqshift`, `transient`
(`transiente`, `transitorio`), `multiband` (`multibanda`), `widener`
(`alargador`) and `granular`. The engine runs them in its own order,
which `voices::EFFECTS` follows. The stand-in has none of them; the tape
puts its part about 9 ms late, which Manguebyte reports and nothing yet
corrects.

**`tuning:`** (`afinação:`, `afinación:`) is a line of the frame, beside
`key:`: a temperament (`werckmeister iii`, `meantone`, `just`, and the
others Manguebyte names), equal steps (`19-edo`), and the pitch of a note
(`A = 415 Hz`), in any order after commas. A temperament starts from the
tonic of the key unless `in D` says otherwise, since a musician tunes to
the key the piece is in. The language goes on writing keys: the schedule,
the checks and the exercises' notes do not depend on the tuning, and the
editor hands it to every Manguebyte part that plays notes
(`engine.setTuning`); drums have none, and the stand-in, and a DAW plugin
older than revision 1, play twelve equal steps. A sound exercise compares
the tuning as it is written out (`werckmeister iii in C`).

**Controllers** are not in the language yet: they move what an SFZ
instrument binds with `_onccN`, and none of Aratu's recorded voices binds
anything. The sustain pedal (controller 64) on the sampled pianos is the
likely first use.

## More sounds, and the panel by category (8 December 2026)

The Sounds panel was one list of 133 voices. It is now a list of
categories (the families), each folding open to its groups, which the
Rust catalogue defines (`voices::GROUPS`: `keys.pianos`, `keys.organs`,
`drums.brazilian` and so on) so that the panel, the book and a later
editor feature share them. The search looks in everything and opens what
matches; which categories the viewer opened is kept in `localStorage`
(`aratu.sounds.open`), and the panel works without it. The sections are
native `details`, so the keyboard and screen readers work.

159 voices were added, none of them downloads: each is a named setting of
an instrument Manguebyte's engine already has (its preset and knobs), and
some have effects of their own (`fx` in `MB_VOICES`: a chorus on the
accordion, tape on `drums.lofi_tape`). Voice effects never include the
filters, the delay or the reverb, because the part's defaults set those
after the voice does. A chain that names an effect the voice has keeps the
voice's numbers.

`scripts/voices-render.mjs` (part of `npm run smoke`) renders every
voice Manguebyte plays by itself, each in an engine of its own (the shared
reverb and limiter remember the voice before), and fails on a silent,
clipped or non-finite voice, one more than 12 dB from the typical level,
or two voices that are almost one sound. `--audio=` and `--json=` hash the
render, which proved that the 117 voices there before are bit for bit what
they were.

The bare voice codes (`flute`, `clarinet`, `sax`, `trumpet`, `trombone`)
were played by the triangle stand-in, because the editor took a code with
no dot for "no voice written" except `harp` and `harmonica`. It now asks
the table of voices.

## Toward a programming language (9 December 2026)

Aratu already does much of what a programming language does: sequence,
repetition (`x4`, `|: :|`, `%`, `play groove x3, fill`), naming (`pattern`,
`motif`, `row`, `list`, `section`, `form`), lists with an index, built-in
transformations (`riff+2`, `.inv`, `.fast`, `.echo`, `b(3,8)`, the
arpeggiator), seeded chance (`?`, `{a|b}`, `seed`), events in time (`at bar`,
`every`, `now:`, `from bar … to …`), parts in parallel, parameters and
motions. What it lacks is variables and expressions, user functions with
parameters, conditions on the state of the music, counted loops, a formal
grammar and types with musical error messages. The owner will base his
professional master's (computing education) on teaching 7th-graders with
it, so the aim is a real programming language **without losing what makes
it Aratu**.

Four phases were agreed:

1. A formal grammar as the single reference, the remaining inconsistencies
   of the 16 October review settled, and **values** (`let`, `seja`, `sea`)
   with expressions over numbers, notes, degrees and durations, plus
   read-only built-ins (`volta`, `compasso`, `tempo`, `seção`).
2. Motifs and patterns with parameters, and bounded counted loops
   (`para i de 1 a 4`).
3. Conditions (`se`, `senão`, `e`, `ou`, `não`) on the round, the bar, the
   section and chance, with `every N bars:` kept as sugar.
4. Types made visible, and teaching levels.

This section designs phase 1 in detail and sketches the others. The
grammar of the language as it is today is [GRAMMAR.md](GRAMMAR.md); it was
derived from the parser and checked by compiling an example of every
production. Nothing below is implemented yet. Examples of the proposed
syntax are in `text` blocks, not `aratu` ones, because they do not compile
today.

### What stays

The principles agreed in October hold, and the new features are measured
against them:

1. **The music stays the notation.** Bars, beats and symbols are not
   replaced by code. Programming lives *around* the music (values, loops,
   conditions as statements); inside a bar, only a name and a `+n` may
   appear, as a motif already does (`riff+2`).
2. **Changes land on musical time.** A value changed while playing takes
   effect at the next bar line, like any edit; `now:` keeps its meaning.
3. **A local change is a local edit.** Changing `seja raiz = lá2` to
   `ré2` moves every line that uses `raiz`, which is the point of a value;
   nothing else restarts, and lines keep their place.
4. **Predictable.** The same text, seed and live anchors give the same
   events, bit for bit. Numbers are exact fractions (the `Ratio` the
   scheduler already uses), so `1/3` of a beat is a third and not
   0.333…
5. **Declarative.** The order of lines does not change their meaning:
   values are collected before anything is read, as motifs are today.
6. **Three languages.** Every new word gets its Portuguese and Spanish
   words in `words.rs`, the single list, and the same piece in the three
   languages gives the same events.
7. **A musician's words.** Every new mistake has a message that says what
   happened in the music and how to write it, in the three languages.
8. **An error never stops the music.** While the text has an error, the
   last version that worked keeps playing.
9. **No ceremony.** No `fn`, `main` or `const`. Phase 1 adds one statement
   word (`seja`) and one operator word (`mod`).

### A new rule: totality

**Every piece finishes being computed.** Every loop has a bound known when
the piece is read, and nothing may call itself, so the computation of a bar
always ends, in a time proportional to the size of the text. The *music*
loops forever; the *computation* of each bar never does.

Why it matters on stage: the editor compiles the text on every keystroke
in WebAssembly, and the scheduler renders each bar a little before it
sounds. A computation that does not end freezes the editor and leaves the
hall in silence, and there is no "stop" button inside a hung tab. A
language for live performance must not be able to hang, in the same way
that a piano cannot jam because of the piece played on it.

Why it matters in class: a 12-year-old should not have to debug a program
that never answers. With totality, every mistake is a message, not a
frozen screen; and the idea of a loop that never ends can still be taught,
with music, on purpose: the line that repeats forever is already the
first thing students meet.

How it holds, phase by phase:

- Phase 1: values may depend on values, but not in a circle (an error
  names the circle). Expressions have no calls. Motifs using motifs keep
  their depth limit (`MAX_DEPTH` in `motifs.rs`), and a motif that uses
  itself becomes an error that names the circle instead of a depth.
- Phase 2: a `para` loop's bounds are constant expressions (no built-ins),
  with at most 256 rounds, nested loops counted together; motifs with
  parameters may not use themselves, directly or through others.
- Phase 3: a condition is an expression; it has no loop of its own.
- There will be no `while` and no recursion. A piece that would unroll to
  too much (more than a fixed number of events per bar) is told as a
  message, as the beat count of a bar is today.

### Phase 1 in detail

#### Values: `let`, `seja`, `sea`

```ebnf
let_stmt   = KW(let) name "=" expr ;
```

```text
seja raiz = lá2              // pt
sea raíz = la2               // es
let root = a2                // en
```

A `let` is a statement of its own: it may be written at the top of the
piece or inside a `pattern`, `section` or part block, never after a time
(`no compasso 9: seja x = 3` is an error; see "Names and scope"). It names
a **value**: a number, a note, a duration or a quantity with a unit. It
does not name music: bars, beats and melodies keep their own names
(`motif`, `list`, `row`, lines and patterns).

#### Kinds of value

| Kind | Written | Notes |
|---|---|---|
| number | `3`, `0.5`, `2/3`, `-1` | exact fractions; `2/3` is two thirds |
| percentage | `50%` | the number 0.5 in an expression |
| note | `lá2`, `c4`, `fá#3`, `sib4` | the octave is required in a value |
| duration | `2 tempos`, `1 compasso`, `3 colcheias`, `16 semicolcheias` | a count and a unit of time; `16ths`, `8ths` too |
| semitones | `3 st` | for moving notes by semitones |
| quantity | `300 Hz`, `4 kHz`, `20 ms`, `2 s`, `-6 dB` | the units parameters take today |
| section name | only from `seção` | phase 3 compares it |

There is **no kind for degrees**: inside a bar, a number is a degree of the
key, as today (`| 1 3 5 8 |`), so `seja grau = 5` and `| 1 3 grau 8 |`
play the degree 5. Outside a bar a number is a number.

#### Operators and precedence

From the tightest to the loosest; operators of one level group from the
left.

| Level | Operators | Example |
|---|---|---|
| 1 | literal, name, built-in, `( … )` | `raiz`, `volta`, `(compasso mod 4)` |
| 2 | a unit after a value | `2 tempos`, `n st`, `(n + 1) colcheias`, `50%` |
| 3 | `-` before a value | `-1`, `-passo` |
| 4 | `*`, `/`, `mod` | `passo * 3`, `compasso mod 4` |
| 5 | `+`, `-` | `raiz + 2`, `forca - 0.1` |

```ebnf
expr       = term { ( "+" | "-" ) term } ;
term       = unary { ( "*" | "/" | KW(mod) ) unary } ;
unary      = [ "-" ] unit_value ;
unit_value = primary [ unit ] ;
primary    = number | note | name | builtin | "(" expr ")" ;
unit       = unit_of_time | "st" | "%" | "Hz" | "kHz" | "ms" | "s" | "dB" ;
```

Modulo is the word `mod`, not `%`, because `%` already means a percentage
(`50%`) and a repeated bar (`| % |`). `a mod n` is always between 0 and
`n - 1`, also for a negative `a`, and `n` must be a whole number above 0.

What each combination means:

| Expression | Gives | Meaning |
|---|---|---|
| number `+ - * /` number | number | exact arithmetic; `/ 0` is an error |
| number `mod` number | number | the remainder, from 0 |
| note `+` number, note `-` number | note | that many **degrees** of the key in force in the bar where it plays, as `riff+2` today; a note outside the scale keeps its distance from the scale note below |
| note `+` semitones | note | that many semitones: `dó4 + 3 st` is `mib4` |
| note `+` note, note `*` anything | error | to play notes together, write `dó4+mi4` in the music |
| duration `+ -` duration | duration | kept unit by unit and turned into beats with the meter of the bar where it is used (`1 compasso` is 4 beats in 4/4, 2 in 6/8) |
| duration `*` number, number `*` duration, duration `/` number | duration | `passo * 3` is three steps |
| quantity `+ -` quantity of the same unit | quantity | `300 Hz + 50 Hz`; `4 kHz` is `4000 Hz` |
| quantity `*` number, quantity `/` number | quantity | `300 Hz * 8` |
| anything with a different kind | error | told in musical words (see the messages) |

The degree is the step of the key, so `+1` is the next note of the scale,
for notes, motifs and degrees alike: `dó4 + 1` is `ré4` in C major, and
`riff+1` moves every note of the motif one step. Semitones are always
written: `st`.

**Inside a bar** only these forms are new, mirroring motifs, and no space
may be written (a space is the next beat):

```ebnf
value_use  = name [ ( "+" | "-" ) ( integer | name ) [ "st" ] ] ;
```

`raiz`, `raiz+2`, `raiz-1`, `raiz+passo`, `raiz+3st`. After a **note
written out**, `+` still joins a chord (`dó4+mi4`, `c4+4` is C with the
degree 4); after a **name**, `+` followed by a number moves it, and `+`
followed by a note joins a chord (`raiz+mi4`). A longer calculation goes in
a `seja` first: calculate in a value, use the name in the music.

#### Where an expression may be written in phase 1

- after `seja name =`;
- as a parameter's value and as the target of a motion
  (`baixo.volume = forca - 0.1`, `-> 300 Hz * 8 over 4 bars`);
- as the number of a transformation (`hh.rotate passo`,
  `melodia.transpose salto`, `melodia.eco passo * 3 x2`);
- as a length (`over meio`, `em passo * 16`);
- as a tempo (`tempo 100 + 20`, `rit to fim over 2 bars`);
- inside a bar, in the forms above;
- as a bar number or a beat (`no compasso refrão_começa:`), and in the frame
  of the piece (`andamento: base`), but only **constant** expressions there:
  no built-in may be used in a time or a header, since those place the
  music before it plays.

#### The built-ins

| English | Português | Español | Value | Counts from |
|---|---|---|---|---|
| `bar` | `compasso` | `compás` | the number of the bar being played, in the whole piece | 1 (0 is the pickup) |
| `loop` | `volta` | `vuelta` | which time round the enclosing line, pattern or section is in | 1 |
| `beat` | `tempo` | `tiempo` | the beat of the bar where the symbol starts (only inside a bar) | 1 |
| `section` | `seção` | `sección` | the name of the form's section playing now (empty without a form) | — |

What "enclosing" means for `volta`:

- in a **line** (a value used in its bars): the rounds of that line since
  it began to sound. A line of two bars is in round 1 in bars 1–2, round 2
  in bars 3–4. `at bar 9: melodia = …` starts its own round 1 at bar 9.
- in a **pattern** block: the rounds of the pattern since the `play` that
  plays it; `play groove x3, fill` counts the phrase, so `groove` is in
  round 1 for its three times, and the next phrase is round 2.
- in a **section** block: how many times the form has reached that
  section, counting each time of `verso x2`.
- at the **top** of the piece there is no round: `volta` is an error there
  that suggests `compasso`.

`seção` is read in phase 1 but only compared in phase 3; until then, using
it is an error that says so.

**When a built-in is evaluated.** Aratu does not unroll a piece into one
timeline: a piece loops forever, and the scheduler lays out bars on
request (`schedule::render`, a pure function of the text, the seed, the
anchors and the bar). So:

- An expression with no built-in is **constant**: it is computed once, when
  the text is read, and every mistake in it (a kind that does not fit, a
  division by zero, a note off the keyboard) is an error in the editor
  before anything plays.
- An expression with a built-in, directly or through a value, is
  **time-varying**. Its kinds are checked when the text is read, but its
  number is computed **when the scheduler lays out a bar**: once per bar for
  `compasso`, once per bar of the line for `volta` (the value stays the same
  through a round), once per symbol for `tempo`. It is never computed "per
  loop iteration at compile time", because there are infinitely many
  iterations; and computing it costs a few arithmetic steps, so it cannot
  slow the scheduler.
- A value that can go wrong only at some bar (`raiz + volta` running off
  the top of the keyboard in round 60) cannot always be seen when the text
  is read. The compiler tries the first 64 bars and warns; past them, the
  scheduler never fails: the note is left out and the editor shows a
  warning naming the bar (this needs a list of warnings in
  `schedule::Rendered`).

**With a live edit.** `compasso` belongs to the piece and an edit never
changes it. `volta` counts from the line's anchor, the bar from which the
line has been sounding, which the editor keeps across versions
(`Options::anchors`). So fixing a note of a line in round 7 leaves it in
round 7; a line typed while playing starts in round 1 at the next bar line;
replacing `play groove` with `play other` starts the pattern's rounds again.
The new text takes effect at the next bar line, and since a built-in is
computed per bar, the new expression simply takes the value of that bar:
nothing jumps back.

**With `seed`.** Built-ins draw no chance and use none of the random
stream: a piece gives the same choices with or without values. Chance stays
keyed by the seed, the line, the bar and the symbol. One thing must be
fixed **before** phase 1: today the symbol is keyed by its byte offset in the
whole text (`schedule.rs`, `lay_out`, `0x5eed ^ h.span.start`), so adding a
`seja` line above a melody would change how the melody improvises,
breaking "same seed, same improvisation" each time a student adds a value.
The key should be the symbol's place **in its line** (its ordinal among the
line's symbols), which also makes chapter 16's promise true: changing one
line no longer changes the others (GRAMMAR.md, section 6). This fix changes
the realised improvisation of existing pieces with chance once, so it goes
in its own pull request, announced, before the golden events below are
recorded.

#### Names and scope

Aratu has these kinds of names today: parts (`baixo`, `drums`), lines
(`bd`, `melodia`), patterns, sections, definitions (motifs, rows, lists),
parameters (dotted paths) and the catalogue of voices and effects
(`synth.saw`, `lowpass`). The rules for values keep them apart:

1. **The left side decides, as today.** `seja x = 3` is a value. `x = 3`
   stays a parameter for every part (today it is one, with an "unknown
   parameter" warning); `bd = b - b -` stays a line; `baixo.volume = 1`
   stays a parameter, and a dotted name is never a value (`seja baixo.volume
   = 1` is an error that says to drop `seja`).
2. **Values share one set of names with motifs, rows and lists.** A name
   defined twice there is an error naming both places.
3. **A value may not be named** like a note (`mi`, `e`, `sol4`, `fá#`), a
   dynamic (`p`, `mf`), a keyword in any language (`tempo`, `toque`), a
   built-in, or a part, line, pattern or section of the piece. Each has its
   own message. (Today a motif *may* be called `e` and silently replaces the
   note E in every beat; that becomes a warning, see below.)
4. **Top-level values are seen everywhere**, above and below, as motifs
   are. A value in a block is seen only in that block and the blocks inside
   it, and may not reuse a name from outside: there is no shadowing.
5. **One value per name for the whole piece.** A value does not change with
   time: to change it, edit the text (which is how a live coder changes
   it); to make something depend on time, use a built-in. `seja` after a
   time is an error.
6. **No circles.** `seja a = b + 1` and `seja b = a` is an error naming both.
7. **In a bar**, a word is looked up as today first (a motif, then a list,
   then a note, degree or drum symbol) and then as a value. Since values
   cannot be named like notes, nothing written today changes.
8. **In an expression**, a name is a value or a built-in, and nothing else:
   `baixo.volume * 2` (reading a parameter) is an error in phase 1, since a
   parameter can move while it plays.

A knob: the editor already draws a knob next to a parameter's number. The
literal in a `seja` gets one too, and turning it changes every use, at the
next bar line.

#### Settling the 16 October inconsistencies

GRAMMAR.md, section 6, lists what is still written differently in
different places, found by compiling. The proposal, with one spelling to
teach for each idea, and the guarantee that no piece that works today
changes its events (new spellings are added, never removed; what was
silently accepted gets a warning, and a warning plays nothing different):

1. **Repeat counts: `x3` everywhere.** `x3` is the spelling taught; `3x`
   and `×3` are accepted in every place that takes a count (`play`, `form`,
   `echo`, `:|`, beats). In a beat the count stays glued to what it repeats
   (`[mi4 ré]x4`, `riffx4`), because a spaced `x` is the crash in a drum
   line; a spaced `[…] x4` gets its own message instead of "not a note".
   `| - x8 |` stays spaced: it counts bars, not beats.
2. **Moving notes: `+n` is degrees, `st` is semitones, everywhere.** After a
   motif, a value or a degree, `+2` is two steps of the key and `+2st` two
   semitones. The verb `.transpose` keeps counting semitones when no unit is
   written (today's meaning, so no piece changes), but warns and suggests
   writing the unit: *"`.transpose 2` sobe 2 semitons; escreva `+2 st` para
   deixar claro (sem `st`, `+2` são graus)"*. With the unit it is quiet:
   `.transpose +2 st`, and `.transpose +2 graus` (`degrees`, `grados`).
3. **Transformations of a motif in any order, applied left to right.**
   `riff+2.inv` becomes valid and means "two steps up, then inverted";
   `riff.inv+2` keeps meaning "inverted, then two steps up" (they differ).
   The names taught are the short ones, `.inv`, `.retro`, `.ri`, the same
   for motifs, rows and lines; the long ones stay as synonyms.
4. **Durations: one `length` everywhere.** A count (a fraction allowed, or
   a duration value) and a unit, `bars`, `beats`, `eighths` or
   `sixteenths`, with `8ths`, `16ths` and `32nds` accepted everywhere, so
   `over 4 16ths`, `echo 2 16ths` and the arpeggiator's `4 sixteenths` all
   work. `every` keeps counting bars only, since it lands on bar lines, and
   `every 2 beats` keeps its message.
5. **`%` always divides by 100.** A bare number keeps the unit each verb
   has today (`density 50` is 50%, `velocity 0.8` a factor);
   `velocity 80%` becomes accepted; `density 0.5` keeps meaning half a
   percent but warns: *"`densidade 0.5` deixa só meio por cento das batidas;
   você quis dizer `50%`?"*
6. **Whole numbers stay whole, with a word.** Where a whole number is
   needed (`rotate`, `transpose` in semitones, `fast`, `slow`, counts), a
   fraction keeps being cut as today, with a warning saying to what.
7. **Nothing accepted in silence.** A motif, row or list named like a
   note, and two patterns with the same name, become errors with a message
   (decided 9 December: they were bugs, not spellings). `every …: play a
   x2, b` and `every …: play a once` are either honoured or told as an
   error; `density 0.5`, `transpose -1.5` and `rotate 1.5` get either an
   explicit meaning or an error. Which one is decided, tested and documented
   in the pull request that fixes the key of chance, before phase 1.
8. **`| temas.random |` in a bar** is accepted, as `temas.random` for a
   whole line is, and the self-contradicting message goes.
9. **Headers keep their colon.** `tempo: 120` is the frame, `tempo 120` a
   change; `tempo = 120` gets *"o andamento da peça se escreve `tempo: 120`"*.
   `tuning` joins the headers that get "did you mean".

#### Messages for the new mistakes (Portuguese)

Each will have its Spanish and English text in `diag.rs`, as every message
has.

| Mistake | Message |
|---|---|
| `seja = 3` | Falta o nome do valor depois de `seja`: `seja raiz = lá2`. |
| `seja raiz lá2` | Falta `=` depois de `seja raiz`: `seja raiz = lá2`. |
| `seja raiz =` | Falta o valor depois de `seja raiz =`: um número, uma nota (`lá2`) ou uma duração (`2 tempos`). |
| `seja mi = 3` | `mi` já é uma nota; escolha outro nome para o valor, como `alvo` ou `nota_alta`. |
| `seja tempo = 3` | `tempo` é uma palavra do Aratu; escolha outro nome para o valor. |
| `seja baixo = 3`, with a part `baixo` | `baixo` já é o nome de uma parte; escolha outro nome para o valor. |
| `seja raiz` twice | `raiz` tem dois valores, nas linhas 3 e 9; um nome guarda um valor só. |
| `seja a = b + 1`, `seja b = a` | `a` depende de `b`, e `b` depende de `a`: um valor não pode depender de si mesmo. |
| `raix + 2` | Não conheço `raix`; você quis dizer `raiz`? |
| `seja raiz = lá` | Num valor, a nota precisa da oitava: `lá2`, não `lá`. |
| `dó4 * 2` | Não dá para multiplicar uma nota. Para subir, some graus (`dó4 + 2`) ou semitons (`dó4 + 2 st`). |
| `dó4 + mi4` | Somar duas notas não dá uma nota. Para tocá-las juntas, escreva na música: `dó4+mi4`. |
| `dó4 + 1.5` | Uma nota sobe um número inteiro de graus: `+1` ou `+2`, não `+1.5`. |
| `1 tempo + 2` | `2` não tem unidade: some durações com unidade, como `1 tempo + 2 tempos`. |
| `300 Hz + 20 ms` | Não dá para somar `Hz` com `ms`: são medidas diferentes. |
| `passo / 0` | Divisão por zero em `passo / 0`. |
| `compasso mod 0` | `mod 0` não tem resto; use um número inteiro maior que zero, como `mod 4`. |
| `hh.rotate 3/2` | `rotate` gira um número inteiro de partes, e `3/2` dá 1,5. |
| `no compasso volta:` | O compasso de uma mudança precisa ser fixo; `volta` muda a cada volta. |
| `andamento: 100 + compasso` | O andamento da peça precisa ser fixo; para mudar com o tempo, use `no compasso 9: tempo 120` ou um `rit`. |
| `volta` at the top of the piece | `volta` conta as voltas de uma linha, de um padrão ou de uma seção, e aqui não há nenhum. Para contar compassos, use `compasso`. |
| `tempo` outside a bar | `tempo` só tem valor dentro de um compasso: é o tempo onde a nota cai. |
| `seção` in phase 1 | `seção` só serve para comparar (`se seção == refrão`), o que ainda não existe. |
| `no compasso 9: seja x = 3` | Um valor não muda com o tempo. Para mudar a música no compasso 9, escreva a mudança: `no compasso 9: baixo.volume = 0.5`. |
| `seja baixo.volume = 1` | Nomes com ponto são parâmetros; escreva sem `seja`: `baixo.volume = 1`. |
| `melodia = raiz` | Uma linha precisa de compassos: `melodia = \| raiz _ _ _ \|`. |
| `toque raiz` | `raiz` é um valor, não um padrão; `toque` precisa de um padrão. |
| `baixo.volume * 2` in an expression | Ainda não dá para ler um parâmetro numa conta, porque ele pode estar se movendo. Guarde o número num valor: `seja forca = 1`. |
| `raiz + volta` off the keyboard | `raiz + volta` passou da nota mais aguda (sol9) no compasso 40, e essa nota não tocou. |
| `x` used in an expression, and `x = 3` written | `x = 3` define um parâmetro de todas as partes; para um valor, escreva `seja x = 3`. |

#### Keywords

| English | Português | Español | Where it is read |
|---|---|---|---|
| `let` | `seja` | `sea` | at the start of a statement, before a name and `=` |
| `mod` | `mod` | `mod` | between two values |
| `bar` | `compasso` | `compás` | in an expression |
| `loop` | `volta` | `vuelta` | in an expression |
| `beat` | `tempo` | `tiempo` | in an expression inside a bar |
| `section` | `seção` | `sección` | in an expression |
| `degrees` | `graus` | `grados` | after `.transpose n` |
| `st` | `st` | `st` | after a number |

Words that already mean something, and how the places tell them apart:

| Word | Already means | New meaning | Told apart by |
|---|---|---|---|
| `volta`, `vuelta` | `back` in a motion (`, volta em 2 tempos`) | the round | `back` follows `,` after a motion and is followed by `over`; the built-in appears only in an expression |
| `loop` | `loop` in a motion (`, loop`) | the round, in English | the same |
| `compasso`, `compás` | `meter:` before `:`, `bar` after `no`/`at` | the bar number | the built-in appears only in an expression |
| `tempo` | `tempo:`/`tempo 120` at the start of a statement; the beat after a bar number | the beat | only in an expression inside a bar; the bpm stays the header `tempo:` (`andamento:`), and the English built-in is `beat` |
| `seção`, `sección` | `section name {` | the current section | a block header is a name followed by a name and `{` |
| `seja`, `sea` | nothing; `seja = \| … \|` is a line called `seja` today | `let` | a value needs a name between `seja` and `=`, so that line keeps its meaning |

### Phases 2 to 4, sketched (not final)

**Phase 2: motifs and patterns with parameters, and counted loops.**

```text
tom: dó maior
motivo subida(n) = [n n+1 n+2 n+1]
melodia = | subida(dó4) subida(ré4) subida(mi4) subida(dó4) |

padrão virada(forca) { caixa = ss ss SS SS; caixa.velocity forca }
toque virada(0.8)

para i de 1 a 4 {
  no compasso i * 8: toque virada(i / 4)
}
```

`for i in 1 to 4 { … }` in English, `para i de 1 a 4 { … }` in Spanish
too. A loop is unrolled when the text is read, as `x4` is: the example is
four `no compasso` statements, at bars 8, 16, 24 and 32. The bounds are
constant expressions, at most 256 rounds in all. `para`, `de` and `a` are
already `to`, `from` and `to` (and `a` is a note), but at the start of a
statement and in these positions nothing else can be meant. A motif with
parameters is called with parentheses; since a motif may not be named like
a note, `b(3,8)` stays a Euclidean rhythm. A loop may also write beats
inside a bar, bounded the same way: `| para i de 0 a 3: dó4+i |` is four
beats, `dó4 ré4 mi4 fá4` in C major.

**Phase 3: conditions.**

```text
se volta == 4: toque virada uma vez
se compasso mod 8 == 1 e acaso 50%: adicione prato uma vez
se seção == refrão {
  baixo.volume = 1
} senão {
  baixo.volume = 0.6
}
```

A condition is computed at each bar line, like a time-varying value; when
it holds, the statement holds for that bar, as `from bar g to g:` does.
`acaso 50%` (`chance 50%`, `azar 50%`) draws from the seed, keyed by the
statement and the bar, so it improvises the same way each time from the
start. Comparisons are `==`, `!=`, `<`, `<=`, `>`, `>=`; the words are
`if`/`se`/`si`, `else`/`senão`/`sino`, `and`/`e`/`y`, `or`/`ou`/`o`,
`not`/`não`/`no`. Clashes: `si` is the note B and `e` the note E (both read
as words only after `se`/`if` and before `:`), `no` is already `at` (as
`at`, it is followed by `compasso`).

`every` stays, as sugar with an exact meaning: `every N bars: X`, where `X`
lasts `L` bars (1 for most things, the pattern's length for `play`), is
`if (bar + L - 1) mod N == 0: X`, so for a one-bar `X` it is
`if bar mod N == 0`; `every N bars, first: X` is `if bar mod N == 1`. A
test renders both spellings and compares every event.

**Phase 4: types and teaching levels.** The kinds of phase 1 (number,
note, duration, quantity, section name) and music (a melody, a drum line, a
motif) become visible: the editor shows `raiz: nota (lá2)` on hover, and
every kind mistake is told with those words. A drum motif used in a
melody line, read today as notes or drums by trying, becomes a kind
mistake. Teaching levels switch features on step by step: level 1, music
only; level 2, values and expressions; level 3, parameters, motifs with
parameters and loops; level 4, conditions. A word from a later level gets
*"`para` ainda não apareceu: ele chega no nível 3"* instead of "I do not
understand this line". The level is chosen in the editor, never written in
the piece, so the same piece plays the same at every level.

Added to phase 4 on 9 December, approved by Alesson, not built yet:

1. **One language per piece.** The editor warns when a piece mixes the
   keyword languages (`toque` and `play` in one text) and offers to write
   the whole piece in one of them.
2. **The same piece in another language.** A view, "ver esta peça em
   inglês / espanhol / português", shows the same program with the other
   language's keywords (names, notes and numbers untouched), as a bridge
   from the student's language to English keywords like Python's. The
   model is Hedy (Hermans, 2020), a gradual programming language whose
   levels and keywords are localized, so that children start in their own
   language and move step by step towards Python.
3. **No keyword means two things where both fit**, in any of the three
   languages: enforced by the test over `words.rs` added with phase 2
   (`words::CONTEXTS`, `no_word_means_two_things_in_one_place`).

### Migration: no piece changes meaning

The claim: every piece that compiles today gives bit for bit the same
events after phase 1, and the same errors (new warnings allowed, from the
list above). Why it holds:

- Every new statement word starts a line that is an error today
  (`let x = 3`, `seja x = 3`, `if …`, `for …` were compiled: "I don't
  understand this line", "did you mean `form`?").
- Expressions appear only where a single number is written today; a single
  number is an expression with the same value.
- New words are read only in new places (after `seja`, in expressions); no
  existing word changes meaning where it is read today (the table of
  clashes above).
- Values cannot be named like anything that exists, and in a bar the
  lookup of today comes first.
- The fixes of the inconsistencies only add spellings and warnings, with
  two exceptions decided on 9 December, both in the pull request before
  phase 1: definitions named like a note and patterns defined twice become
  errors (such a piece did not play what it said).
- The one change of events, the key of chance, goes before phase 1 in its
  own pull request, and is the only one allowed to regenerate the goldens.
  The pieces with `?` or `{a|b}` whose improvisation changes are listed
  there.

How it will be tested:

1. **Golden events.** After the chance-key fix and before any phase-1
   code, a test records, for each `examples/*.aratu` and each `aratu` block
   of the book in the three languages (manual, lessons, "inside"), the events
   of bars 0 to 64 with the default options and with seeds 1, 7 and 42,
   written canonically (bar; beat as an exact fraction; time and length to
   the nanosecond; part, line, kind, velocity, accent, span, grace). The
   examples keep their full event lists in `crates/aratu/tests/golden/`;
   the book's blocks keep a 64-bit FNV-1a digest each (the hash `model.rs`
   already has; no new dependency). Every phase-1 pull request runs it, and
   it must pass unchanged.
2. **Golden messages.** The same files' diagnostics, in the three
   languages: errors identical; new warnings only from an allow-list.
3. **The grammar's examples.** The probes used to write GRAMMAR.md become
   `crates/aratu/tests/grammar.rs`: one compiled example per production,
   so the grammar and the parser cannot drift apart.
4. **Three languages.** The test that plays one piece written in the three
   languages and compares every event gets the phase-1 examples.
5. **Sugar.** `every` against its `if` spelling, event for event (phase 3).

The order of the work: the chance key and the goldens; the grammar test;
the settled inconsistencies; `seja` with constant expressions; the
built-ins in the scheduler.

### Example pieces in the proposed syntax

None of these compiles today. Each says what it plays.

**1. A value for the bass's root.**

```text
tom: lá menor
andamento: 96
seja raiz = lá2

baixo = | raiz _ raiz+4 _ | raiz+5 _ raiz+4 _ |
```

Plays `lá2 _ mi3 _ | fá3 _ mi3 _`: four and five steps above A in A
minor are E and F. Changing `raiz` to `ré2` while it plays gives
`ré2 _ lá2 _ | si2 _ lá2 _` from the next bar line, and the bass keeps its
place. The same piece in Spanish and English:

```text
tono: la menor
pulso: 96
sea raíz = la2
bajo = | raíz _ raíz+4 _ | raíz+5 _ raíz+4 _ |
```

```text
key: A minor
tempo: 96
let root = a2
bass = | root _ root+4 _ | root+5 _ root+4 _ |
```

**2. Numbers: one value sets the mix.**

```text
andamento: 110
seja forca = 0.8

bateria { chimbal = cc cc cc cc; bumbo = b - b -; caixa = - s - s }
baixo   = | dó2 _ sol1 _ |
piano   = | dó4+mi4+sol4 _ _ _ |

bateria.volume = forca
baixo.volume   = forca - 0.1
piano.volume   = forca / 2
```

The drums at 0.8, the bass at 0.7, the piano at 0.4. The knob is on the
`0.8`: turning it moves the three together.

**3. Durations.**

```text
andamento: 90
seja passo = 1 colcheia

melodia = | mi4 sol lá _ | sol mi ré _ |
melodia.eco passo * 3 x2
pad = | lá3+dó4+mi4 _ _ _ |
pad.lowpass.cutoff = 300 Hz -> 300 Hz * 8 em passo * 16
```

Each note of the melody comes back three eighths later, twice, softer
each time; the pad's filter opens from 300 to 2400 Hz over sixteen eighths,
two bars of 4/4, and stays open.

**4. `volta`: a phrase that climbs each time round.**

```text
tom: dó maior
motivo riff = [mi4 ré dó ré]
seja degrau = volta mod 4

melodia = | riff+degrau riff riff riff | dó4 _ _ _ |
```

The line has two bars, so a round is two bars. Round 1 starts with
`riff+1` (`fá4 mi ré mi`), round 2 with `riff+2` (`sol4 fá mi fá`), round 3
with `riff+3` (`lá4 sol fá sol`), round 4 with `riff` itself (4 mod 4 is
0), and round 5 starts over. The other beats do not move.

**5. `compasso`: a filter in steps.**

```text
andamento: 124
baixo = | dó2 dó2 dó3 dó2 |
baixo.lowpass.cutoff = 200 Hz * (compasso mod 4 + 1)
```

The cutoff is 400 Hz in bar 1, 600 in bar 2, 800 in bar 3, 200 in bar 4,
then 400 again: a step at each bar line, never a glide.

**6. `a cada` is a condition on the bar.**

```text
andamento: 100
padrão levada { chimbal = cc cc co cc; bumbo = b - b -; caixa = - s - s }
padrão virada { caixa = ss ss SS SS }
toque levada
a cada 4 compassos: toque virada
```

The groove in bars 1 to 3, the fill in bar 4, the groove in 5 to 7, the
fill in 8, and so on. In phase 3 the last line may also be written
`se compasso mod 4 == 0: toque virada`, with the same events.

**7. Constant values in times.**

```text
andamento: 120
seja refrão_começa = 9
seja meio = 2 tempos

padrão verso  { chimbal = cc cc cc cc; bumbo = b - b - }
padrão refrão { chimbal = co co co co; bumbo = b b b b; caixa = - s - s }
piano = | dó4+mi4+sol4 _ _ _ | lá3+dó4+mi4 _ _ _ |

toque verso
no compasso refrão_começa: toque refrão
no compasso refrão_começa: piano: cresc até ff em meio
```

The verse in bars 1 to 8, the chorus from bar 9 on, and the piano
growing to *ff* over the first two beats of bar 9. Moving the chorus is
changing one number.

### Open questions for Alesson

All ten were answered the same day; see "Decisions" below.


1. In class, are the Portuguese words taught first (`seja`, `volta`,
   `compasso`), with English as synonyms, or English first?
2. Does `volta` count from 1 (proposed, like `compasso`)? And in
   `verso x2`, are the two times two rounds of the section (proposed)?
3. Keep `+2` as degrees after a name and `.transpose 2` as semitones, with
   the unit written when wanted (proposed)? Or one unit for both?
4. Is it all right that, in an expression, `tempo` is the beat (the
   Portuguese word) and the bpm has no built-in yet?
5. Modulo as the word `mod` rather than `%` (proposed)?
6. Should the number in a `seja` get a knob that moves every use at once?
7. Reading a parameter in an expression (`baixo.volume * 2`): leave it out
   of phase 1 (proposed)?
8. The fix to the key of chance changes, once, how existing pieces with
   `?` and `{a|b}` improvise for the same seed. Do it before phase 1?
9. Teaching levels: written in the piece (`nível: 2`) or chosen in the
   editor?
10. Phase 2: may a loop write beats inside a bar, or only statements?

### Decisions (9 December 2026)

Alesson approved the proposal for phase 1 and answered the questions:

1. **Keywords**: Portuguese and English are equals (Spanish too); the
   Portuguese book and editor teach `seja` and `volta`.
2. **`volta` counts from 1**, and `verso x2` is two rounds of the section.
3. **One rule everywhere**: `+n` is degrees, `+n st` semitones.
   `.transpose n` keeps counting semitones but warns, suggesting `+n st`.
4. **`tempo` in an expression is the beat of the bar**; the bpm stays the
   header `andamento:`/`tempo:`. The English built-in is `beat`.
5. **The remainder is `mod`.**
6. **A `seja` number gets a knob** that changes every use.
7. **No reading of parameters in expressions** in phase 1.
8. **The key of chance is fixed before phase 1.** Pieces with a `seed`
   and chance (`?`, `{a|b}`, `temas.random`) will improvise differently
   once, the day the fix lands; that pull request lists which examples and
   book blocks changed, and this file and the manual say so.
9. **Teaching levels are chosen in the editor**, not written in the piece.
10. **Phase-2 loops may write beats inside a bar too**, always bounded.

The work goes in three pull requests, each merged before the next is
stacked on it: this design; then the key of chance with the clear bugs of
the review (definitions named like notes and patterns defined twice as
errors; `every … play a x2, b` and `once`; `| temas.random |`; `density
0.5`, `transpose -1.5`, `rotate 1.5`); then phase 1 itself, with a book
chapter "Valores e contas" in the three languages and the golden events
proving that every example and book block plays bit for bit as before.

## The key of chance, and the bugs of the review (9 December 2026)

The first of the three pull requests agreed above.

**Chance keyed by place, not by text.** A chance draw (`?`, `?30%`,
`{a|b}`, `density`) was keyed by the seed, the line, the bar and the
symbol's byte offset in the whole text, so a comment, a longer line above
or a space changed an improvisation. It is now keyed by the seed, the line
(its name, as before), the bar, the bar's place in the line's round and the
symbol's place in the bar (its beat and fraction, and how deep in groups and
choices it sits). Comments, spaces, other lines and where `seed` is written
no longer change anything; a different seed still does
(`tests/review.rs`). A side effect: a line played twice in one bar
(`fast 2`) now draws each half apart, where both halves drew alike.

**What changed, once.** Every piece with chance improvises differently from
before, with the same seed. The record of events (`tests/golden.rs`, all
examples and every book block, bars 0 to 64) changed for these and no
others: `examples/chance.aratu`; manual chapter 16 (blocks 30 and 31) and
lesson 19 (blocks 1 to 4), in Portuguese, Spanish and English. A list drawn
with `temas.random` chooses as before (its draw was already keyed by the
round).

**The silent bugs, decided:**

- `every N bars: play a x2, b` plays the whole phrase, ending at the end of
  each group (or starting at its start with `first`); before, only `a`
  played, once. `once` after `every` is an error, since `every` plays it
  once each time already.
- A motif, row or list named like a note (`e`, `sol`, `sib`, `dó4`) is an
  error: it hid the note wherever the name was written.
- Two patterns, or two sections, with the same name are an error; they
  were merged in silence.
- `| temas.random |` alone between bar lines is the same as
  `temas.random`. With other bars or beats it is an error that says why
  (a draw takes the whole line) and how (`| temas.2 |`), and `temas.all`
  sharing a bar gets its own message; the message that refused `.random`
  while offering it is gone.
- `transpose` and `rotate` take whole numbers: `transpose -1.5` was cut to
  `-1` in silence and is now an error that offers `-1` and `-2`.
  `density` keeps counting percent with or without `%`; a number between 0
  and 1 without `%` is an error, since `density 0.5` kept half a percent
  of the hits; `density 0.5%` says it on purpose.

The manual says each of these in its three languages (chapters 13, 14 and
16).

## Phase 1 built: values and sums (9 December 2026)

The third pull request agreed above. What the design said, as built, and
where building it decided something the design had left open or had wrong.

**As designed.** `seja`/`sea`/`let` name a value (a number, a note with its
octave, a duration, semitones, degrees, a percentage, a quantity in Hz, ms
or dB), at the top of a piece or inside a block, seen only there; names may
not be notes, dynamics, keywords, built-ins, or a part's, line's, pattern's,
section's, motif's, row's or list's, and are defined once, with no circles
(`crates/aratu/src/expr.rs`, `parse.rs`). Sums use `+ - * / mod` and
brackets, with exact fractions and overflow told, never wrapped. `+n` is
degrees and `+n st` semitones for notes, values and motifs alike
(`riff+passo` reads a value); `.transpose n` keeps counting semitones and
warns, `.transpose n graus` moves by degrees (`Transform::Degrees`). The
built-ins `compasso`, `volta` and `tempo` (the beat) are computed by the
scheduler as it lays out a bar (`Sound::Value`, `Action::ParamEach`), and
`seção` is told as not yet. Lengths everywhere take fractions, `16ths` and
`8ths`, and values (`over meio`, `eco passo * 3`); `×3` is a count wherever
`x3` is; `[…] x4` spaced is told with the way to write it. A number written
in a `seja` at the top of the piece gets a knob (`id: "value"` in the
editor's controls), which rewrites the text, so every use follows at the
next bar line. The editor's keywords are written from `words.rs` into
`web/src/words.ts`, which a test keeps in step. Every new mistake has its
message in the three languages (`tests/values.rs` checks each). The book
has a new lesson, "Valores e contas" (`learn/24-values.md`, five exercises),
and the manual's reference and keyword tables, and "inside", say it.

**Decided while building:**

- `volta` in a line counts from where the line starts sounding (bar 1, or
  `at bar n`), not from the editor's anchor: lines keep their place in the
  bar when edited live, so a line written while playing counts its rounds
  as if it had been there from the start. A section's rounds go on
  counting when the form starts over (`verso x2` played twice is rounds 1
  to 4).
- Where each built-in is read in phase 1: all three in the notes of a bar
  (`| raiz+volta |`, through a value or written there); `compasso` in a
  parameter's number at the top of a piece or in a part (set again at each
  bar line, as a step). A built-in anywhere else (a time, the frame, a
  verb, a length, a motif's `+`, a parameter in a pattern or section, a
  motion) is told: the number there must be fixed.
- Degrees in a value count in the piece's first key, as motifs do; the
  verb `.transpose n graus` counts in the key in force at the bar.
- Durations add only within one unit (`1 compasso + 2 tempos` is told); a
  unit binds to the value right before it, so half a bar is `0.5 bar` or
  `(1/2) bar`.
- `seja = 3` stays a number for every part, as `x = 3` is, and
  `seja = | … |` a line called `seja`; `seja` alone is told.
- A note computed off the keyboard plays nothing; the first 64 bars and
  rounds are tried when the text is read, and a warning names the bar.
- A value's knob turns from 0 to 1 for a share, and in whole steps around
  a whole number.
- Book blocks that wrote `.transpose +7` now write `+7 st`; the record of
  events shows them playing exactly as before.

**Migration.** Every example and every book block whose text did not
change plays bit for bit as recorded by the previous pull request
(`tests/golden.rs` against `tests/golden.txt` as it was); the nine blocks
rewritten with `st` play the same events too. The record is then written
again with the new lesson in it.

**Left for later:** motif transformations in any order (`riff+2.inv`),
built-ins in a motif's `+` and in motions, conditions on `seção` (phase 3),
`every N beats`.

## Phase 2: functions and counted loops (9 December 2026)

The design of phase 2, from the sketch above and decision 10, before it is
built in two pull requests: functions first (with the three things left
over from phase 1), then loops.

### Functions

A motif or a pattern may take **parameters**, values of the phase-1 kinds
(numbers, notes, degrees, semitones, durations, percentages, quantities):

```text
tom: dó maior
motivo subida(n) = [n n+1 n+2 n+1]
melodia = | subida(dó4) subida(ré4) subida(mi4) subida(dó4) |

padrão virada(alvo) { m = | alvo alvo+1 alvo+2 alvo+3 | }
toque virada(dó4), virada(sol4)
```

- **Calls.** `nome(a, b)`, glued to the name, wherever a motif or a pattern
  name goes today: a beat of a bar (and inside a list's melody), `play`,
  `add`, `every … play`. Arguments are expressions: `subida(raiz+2)`,
  `par(sol4, 2st)`.
- **Inside**, a parameter is a value seen only in the motif or pattern
  (no shadowing: it may not be named like a note, a keyword, a value, or
  another parameter).
- **A motif's arguments may read the music** (`subida(dó4 + volta)`),
  since a motif is laid out in the bar it plays. **A pattern's arguments
  are fixed**: each set of arguments makes one pattern, once, named by them
  (`virada(c4)` in the rhythm map), so `toque virada(volta)` is told.
- **Arity and kind** are told in musical words: `subida` takes one value
  and was given none; a duration where a note goes. A motif's mistakes that
  depend on its arguments are told at the call.
- **No recursion**, direct or through other motifs: the circle is told at
  the definition (`a → b → a`), so a piece always finishes being read. A
  pattern cannot call patterns.
- **No defaults** in phase 2: a call gives every argument.

### The three items left from phase 1

- **Moves in any order, left to right**, like a chain of methods:
  `riff+2.inv` moves two degrees and then inverts around the new first
  note; `riff.inv+2` inverts and then moves. They differ (`[mi4 ré dó]`
  gives sol lá lá# and sol lá# si#), which is worth teaching; several moves
  chain (`riff+1+1` is `riff+2`).
- **A move that reads the music**: `riff+volta`, `riff+compasso`,
  `riff-tempo`, done where the motif sounds; it goes last (`riff.inv+volta`),
  since what is computed as it plays cannot be inverted before.
- **`every N beats:`** starts a moving parameter again every N beats:
  `a cada 2 tempos: pad.lowpass.cutoff = 300 Hz -> 3000 Hz em 1 tempo` rises
  in a beat, stays up for the rest of the two, and starts again. The motion
  must fit in the N beats (counted in beats, eighths or sixteenths).
  Patterns and changes keep counting bars, and are told so.

### Counted loops

```text
para i de 1 a 4 {
  no compasso i * 8: toque virada(dó4 + i)
}
melodia = | para i de 0 a 3: dó4+i |
para cada nota em [dó4 mi4 sol4] {
  …
}
```

- **Words.** `para i de A a B` (pt and es), `for i in A to B` (en), and
  `para cada x em [ … ]`, `para cada x en [ … ]`, `for each x in [ … ]` for
  the items of a written list. `para` is already `to`, `de` already `from`,
  `a` already `to`, `cada` already `every`, `em` and `en` already `at` and
  `over`; the test over `words.rs` shows that none of them is expected in
  the same place as its loop meaning, so they pass. `para cada x em lista`
  needs no change.
- **Bounds are fixed**: numbers, sums and `seja` values, not built-ins,
  since a loop is unrolled when the text is read, as `x4` is. A–B counts
  up or down by one; each name is a value seen in the loop's body.
- **In a bar**, a loop writes beats and takes the rest of the bar:
  `| dó4 para i de 1 a 3: dó4+i |` is four beats. The body may be more
  than one beat; each round writes all of them.
- **At statement level**, a loop writes statements, on its line after `:`
  or in a block with `{ }`; a `seja` inside a loop is told (a value has one
  value).
- **Totality**: a loop has at most 64 rounds in a bar and 256 as
  statements, and a piece at most 1024 rounds in all; more is told with
  the count, before anything plays.

### Keywords

| English | Português | Español |
|---|---|---|
| `motif name(a, b) = …` | `motivo nome(a, b) = …` | `motivo nombre(a, b) = …` |
| `pattern name(a) { … }` | `padrão nome(a) { … }` | `patrón nombre(a) { … }` |
| `for i in 1 to 4` | `para i de 1 a 4` | `para i de 1 a 4` |
| `for each x in [ … ]` | `para cada x em [ … ]` | `para cada x en [ … ]` |
| `every 2 beats` | `a cada 2 tempos` | `cada 2 tiempos` |

### No word means two things in one place

`words::CONTEXTS` lists, from the parser, which keywords each place
expects (the start of a statement, after `at`, a length, the tail of a
motion, an expression, a loop's header…), and a test fails when a word of
`words.rs` stands for two keywords that one place expects. Today it finds
one: `levada`, which is `strum` (a line named `levada = d u`) and
`groove` (`levada samba`), both at the start of a statement, told apart
only by what follows; it is listed as known until Alesson decides. Words
with two meanings in different places pass and are listed for teaching:
`volta` (`back` in a motion, the round in an expression), `tempo` (the
tempo, a beat after a bar number, the beat in an expression), `compasso`
(the meter before `:`, a bar after `no`, the bar in an expression), `para`
(`to` in a range, a loop at the start), `cada` (`every`, a loop's `each`),
`em`/`en` (`at`, `over`, a loop's `in`), `de`/`do`/`a` (keywords and
notes).

### Phase 2 built (9 December 2026)

Functions in one pull request, loops in the next, as designed above. What
building them decided:

- A value or a parameter stands for a note inside brackets too
  (`[n n+1 n+2]`), and after a written note `+` with a value moves the
  note by that value (`dó4+i`), or joins it when the value is a note;
  `dó4+mi4` and `c4+4` stay chords.
- A loop in a bar is written inline and takes the rest of the bar
  (`| sol4 para i de 3 a 1: dó4+i |`), which keeps bars readable and
  needs no new brackets.
- A pattern called with arguments is made once for each set of values
  and named by them (`subida(c4)`); a call with the same values reuses it.
  A verb inside a pattern (`caixa.velocity forca`) still reaches every line
  of that name, as verbs do.
- `every N beats` restarts a moving parameter; everything else keeps
  counting bars.
- Limits: 64 rounds for a loop in a bar, 256 for a loop of statements,
  1024 for all the loops of a piece's statements; expressions keep their
  phase-1 bounds; motifs their depth.
- Migration: the record of events (`tests/golden.rs`) passed unchanged
  with both pull requests; the new lesson, "Funções e laços"
  (`learn/25-functions.md`), is added to it after.


### The two collisions, decided (9 December 2026)

Alesson decided what the no-collision test found:

- **`levada` is only the ready-made groove** (`levada samba`). It is no
  longer a word for `strum`; a line written `levada = d u` is told, with
  `batida = d u` (or `strum`, `rasgueo`) in its place. No example or book
  block used it, so no recorded piece changes; the test's list of known
  collisions is empty.
- **`volta` keeps both meanings**: the way back of a motion
  (`, volta em 2 tempos`) and the round in a sum (`dó4 + volta`). The
  places never meet, and the manual (chapter 18) and the lesson
  "Valores e contas" now say so, in the three languages.

## Phase 3: conditions (9 December 2026)

Designed and built in one pull request.

### Design

```text
se volta == 4: toque virada uma vez          // pt
si vuelta == 4: toca redoble una vez         // es
if loop == 4: play fill once                 // en

se par(compasso): adicione prato senão: adicione palmas
se seção == refrão {
  baixo.volume = 1
} senão {
  baixo.volume = 0.6
}
melodia = | dó4 _ se ímpar(volta): mi4 sol4 senão: sol4 mi4 |
```

- **Where.** At the start of a statement, on one line (`se …: X senão: Y`)
  or in blocks (`se … { } senão { }`, the `senão` on the line after the
  `}` or on the same one, `} senão {`), like the loops; and inside a bar,
  where the condition chooses beats to the end of the bar, in the same
  shape as a loop there, so a bar reads left to right and needs no new
  brackets. Both ways in a bar take the same beats (rests when there is no
  `senão`).
- **What a condition reads.** Comparisons `== != < > <= >=` over the
  phase-1 kinds (numbers, notes, lengths of one unit, quantities of one
  measure); `e`/`ou`/`não` (`and`/`or`/`not`, es `y`/`o`/`no`); brackets;
  `par(x)` and `ímpar(x)` (`even`, `odd`); `acaso 50%` (`chance`, `azar`);
  `seção == nome` for the form's section; values; and the built-ins: at the
  start of a statement `compasso` and `seção` (a statement has no round or
  beat), in a bar also `volta` and `tempo`.
- **When.** At each bar line for a statement, at each beat in a bar, from
  the bar, the round, the section and the seed; no loops, so it always
  ends. A statement under `se` holds in the bars where the condition holds,
  as `from bar g to g` would; a number set under `se` comes back to what
  was before where the condition stops holding.
- **What `se` may hold.** `play`, `add`, a number without a motion,
  `out`/`in`, a dynamic, a verb, `solo`, `breakdown`, `drop`. A line, a
  motion, the tempo, the meter or the key change with `at bar`/`every`, and
  `se` takes no time of its own: both are told.
- **Chance** is drawn from the seed, keyed by the condition's text (and in
  a bar by the line and the bar's place), never by where it is written in
  the file; `senão` takes the same draw, the other way, so exactly one way
  plays.
- **Words, and the collision rule.** `é` cannot be the word for `==`:
  folded it is `e`, which is `and` in the same place, so the test over
  `words.rs` refuses it; `é par` reads as `par(…)` instead. `si` is also
  the note B: in a bar it starts a condition only when a word ending in `:`
  follows. `no` (`not` in Spanish) is `at` at the start of a statement and
  `not` only inside a condition; `o` (`or`) only inside one. The test finds
  no collision.

### `every` as a shortcut

`every N bars: X` is `if bar mod N == 0: X`, and `every N bars, first: X`
is `if bar mod N == 1: X`, for an `X` of one bar (`play` or `add` of a
one-bar pattern, `out`, a number): `tests/conditions.rs` renders both and
compares every event. For a pattern of `L` bars, `every` plays it in the
last `L` bars of each group, which a condition writes as
`compasso mod N >= N - L + 1` (or `== 0` with `L = 1`); and a motion under
`every` ends at the group's end, which a condition does not do. `every`
keeps its own implementation, so no piece changes; the book teaches it as
the shortcut and `se` as the rule behind it.

### Built

`crates/aratu/src/cond.rs` (reading and computing conditions),
`Stmt::cond` and `Command::cond` (a command holds where its condition
does), `Slot::If` (a beat with two ways, chosen where it sounds), the
section playing at a bar in the scheduler, the lesson "Decisões"
(`learn/26-decisions.md`, five exercises), the manual's tables and its
chapter on patterns, "inside", and GRAMMAR.md (142 productions). Messages
for every new mistake in the three languages. The record of events passes
unchanged; the new lesson is added to it after.

## Phase 4, first part: one language per piece (10 December 2026)

The first of the two pull requests of phase 4 (the second is teaching:
`mostrar`, levels, the audit of kind mistakes, BNCC). Both items were
approved on 9 December (see the phase-4 sketch).

### Design

- **The parser says where it read each keyword, and as what.** The
  cursor keeps the keywords it reads (`Cursor::said`), restored with it
  when a reading is undone, and the parser gathers them for the whole
  piece (`Ast::said`): `tempo` the tempo, `tempo` the beat after a bar
  number and `tempo` the beat in a sum are three different entries, and a
  line called `tempo` is none. Where the same keyword is written apart in
  one place, it gets a place name: `to@range` (the `to` of
  `from bar 9 to 16`: `ao`, `hasta el`), `from@loop` and `to@loop`
  (`para i de 1 a 4`, `for i in 1 to 4`), and the articles that go with
  a keyword are kept with it (`en el compás`, `a cada`, `uma vez`).
- **One table of spellings** (`translate::SPELLINGS`): for each keyword,
  how English, Portuguese and Spanish write it. A piece shown in another
  language is the same text with each keyword read replaced by the other
  spelling; names, notes, numbers, comments and spaces are left as they
  are. Italian words (`a tempo`, `tempo primo`, `cresc`, `D.S.`) and the
  sound and effect names are the same in every language and are not
  touched.
- **Which languages a piece is written in** (`translate::languages`): a
  keyword counts for a language when only that language writes it so;
  `tempo`, which English writes for the tempo and Portuguese for the beat,
  counts for none, so a Portuguese piece that starts `tempo: 96` is not
  mixed. A piece is mixed when keywords count for two languages or more.
- **In the editor**, a mixed piece gets a gentle line among the messages
  (not a warning: it plays the same), which opens a new side tab,
  *Línguas*: the counts, buttons to write the whole piece in one language
  (one change, undone with Ctrl+Z), and "ver esta peça em" PT / ES / EN,
  a read-only view of the same piece in that language with a copy button.
  The compiler gives the counts with every compilation (`languages` in the
  program's JSON) and the text on request (`aratu_translate`).
- **Chance in a condition draws the same in every language.** A
  condition's chance (`se acaso 30%:`) was keyed by its text as written,
  so `si azar 30%:` drew differently from `se acaso 30%:`. The key is now
  the text with each keyword of a condition (`e`, `ou`, `não`, `acaso`,
  `par`, `ímpar`, the built-ins and units) written the Portuguese way
  (`cond::key`), so a Portuguese condition keeps the key it had and the
  same condition in English or Spanish draws the same.
- **What is not translated yet**: words read inside the music of a line
  (the arpeggiator's way, a row's `com`/`from`, a list's `.todas`, the
  words of a loop or a condition written inside a bar), line and part
  names (`chords`, `bateria`), and a pattern with parameters never
  called. They stay as written, so the piece plays the same; the test
  below checks it.

### The tests

`tests/translate.rs` takes every example and every Aratu block of the book
(in the three languages), shows it in English, Portuguese and Spanish, and
checks that each plays the same events as the original over 16 bars, and
that going from any language to any other and back gives the same text,
word for word. The record of events (`tests/golden.rs`) is unchanged, and
the no-collision test over `words.rs` still finds none.

## Phase 4, second part: teaching (10 December 2026)

The second pull request of phase 4: `mostrar`, teaching levels, the audit
of kind mistakes and `docs/BNCC.md`.

### `mostrar`

- **`mostrar x`, `muestra x`, `show x`** writes a value in the editor's
  console (a new side tab, *Console*) as the piece plays. It changes no
  sound: a test renders a piece with and without three `mostrar` and
  compares every event. `mostrar` alone writes the bar, and the section
  when the piece has a form; `mostrar seção` the section.
- **When it writes.** A `mostrar` is a command like the others: at the
  top of the piece it holds from where it is written, and `no compasso 9:`,
  `do compasso 9 ao 16:`, `a cada 4 compassos:`, `se …:` and the loops all
  work. At each bar where it holds, the scheduler computes its line
  (`Rendered::printed`), marked *changed* when the bar before had none or
  had another one. The console writes the changed lines, so a value that
  stays (`passo = 3`) is written once and `compasso = 5` at every bar; the
  editor writes a line again when an edit while playing changes it.
- **In the piece's words.** Values are written as the language of the
  `mostrar` word writes them: `raiz + 2 = dó3`, `passo * 2 = 4 tempos`,
  `root + 2 = c3` (`expr::say`).
- **Mistakes.** A motif, a line or a pattern is not a value (`mostrar riff`
  says what `riff` is); `volta` and `tempo` have no value at the top of a
  piece and are told as in a sum; `mostrar` inside a pattern or a section
  is told (it would have no bar of its own there).
- The book's lesson 24 gets a last section, *Ver os valores enquanto
  toca*, in the three languages, after the exercises, so the blocks before
  it keep their numbers in the record of events.

### Teaching levels

Chosen by the teacher in the editor (the *Mensagens* tab), kept per viewer
(`localStorage`, read and written in `try`), never written in the piece:
the piece plays the same at every level.

| Level | What it brings | Lessons |
|---|---|---|
| 1. Notação | everything in lessons 1 to 23 | 0–23 |
| 2. Nomes e repetição | `seja`, `mostrar`, loops, `a cada N tempos` | 24, 25 |
| 3. Valores e funções | sums, `compasso`/`volta`/`tempo`/`seção`, parameters | 24, 25 |
| 4. Decisões | `se`, `senão`, comparisons, `acaso` | 26 |

- **Where each is used** (`level::uses`): the parser notes each use where
  it reads it (a sum where it builds one, a built-in, a loop's header, a
  condition, a `seja`, a parameter list), in the statements and inside
  bars. Noting costs nothing outside `uses`, which reads the piece with the
  notebook open. The compiler gives the uses with every compilation
  (`uses` in the program's JSON).
- **In the editor**, a use above the chosen level gets one gentle line per
  line of text and feature among the messages (not a warning): *"Um laço
  (`para`) ainda não apareceu no nível 1: chega no nível 2, na lição 25,
  Funções e laços"*. The words of later levels stay uncoloured: the
  highlighting reads a level for each word (`LEVELS` in `words.ts`, written
  from `level::word_level`), the lowest of the keywords the word stands for,
  so `cada`, `compasso`, `volta` and `acaso`, which notation uses too, keep
  their colour at level 1. The editor has no completions, so there is
  nothing else to hide.
- **The test** (`tests/teaching.rs`): every block of lessons 0 to 23, in
  the three languages, uses nothing after level 1; lessons 24 and 25
  nothing after level 3; and each feature is used in the lesson the editor
  names for it.

### The audit of kind mistakes

Every message about kinds from phases 1 to 3 now says what it found, with
the value, in the student's language:

| Before | Now |
|---|---|
| `KindMismatch`: "this sum mixes things that do not go together" | `KindsMixed { op, left, right }`: "não dá para somar uma duração (2 tempos) e uma nota (lá2): …", with a hint for each operation |
| `KindMismatch` for `-raiz` | `NoteNegative`: a note takes no minus sign; to go down, take away degrees or semitones |
| `KindMismatch` for `lá2 Hz` | `UnitAfter { got }`: a unit goes after a number, and this is a note (lá2) |
| `UnitsDiffer` | `UnitsDiffer { left, right }`: "`300 Hz` e `20 ms` são medidas diferentes" |
| `MissingUnit` | `MissingUnit { with }`: one side is a duration (1 tempo) and the other a number with no unit |
| `CompareKinds` | `CompareKinds { left, right }`: "não dá para comparar um número (1) com uma nota (dó4)" |
| `ParityWhole` | `ParityWhole { got }`: … and this is a number (1.5) |
| `WrongKind { want }` | `WrongKind { want, got }`: "aqui vai um número inteiro, e veio uma nota (lá2)" (at every place where the value is known; one place, a note computed for a chord, has none) |

New: `ShowNotValue { name, by }` and `PrintInBlock`, for `mostrar`.

### BNCC

`docs/BNCC.md` maps each Portuguese lesson to the four concepts of
computational thinking of the BNCC Computação (abstração, decomposição,
reconhecimento de padrões, algoritmos). The habilidade codes could not be
checked against the official document, so every one says *código a
conferir*.

## The end of a piece, and examples that end (10 December 2026)

Until now every piece was a loop: a form started again when it reached its
end. For a teacher who opens an example in class and wants a whole piece,
with an intro, a development and an end, the language needed one way to
finish, the smallest that fits it.

- **`form: intro verse x2 chorus outro once`** (`uma vez`, `una vez`: the
  word `play` and `add` already use). The form plays through one time and
  the piece ends. Without `once`, nothing changes.
- **What ends.** `Piece::end()` is the last bar of the form. `render` makes
  no bars after it, so nothing new starts there, in the sections, in the
  lines outside them or in the commands; what sounds in the last bar rings
  to its own end. The editor gets `end` with the program. The player
  schedules no bar after it, waits for the last bar and three seconds of
  tail (the reverb's decay), then stops and says the piece ended; playing
  again starts from the top.
- **Where it is taught.** The form lesson (13) gets a last section, *O fim
  da peça*, after the exercises so the blocks before it keep their numbers,
  and the manual's form chapter one sentence, in the three languages.
  `GRAMMAR.md`: `form_h` ends in `[ once ]`.
- **The examples.** Thirteen examples now end:
  - Nine are rewritten with an intro, a development and an end: form,
    trance, chamber, melody, waltz, manguebeat, drum-and-bass, g-funk and
    chance.
  - Four are new, in Portuguese, one for each of the programming features:
    baião (`seja` and a motif with a parameter), escada (loops, a round),
    decisões (a ciranda with `se`, `senão`, `seção` and `acaso`) and contas
    (`mostrar`).
  - The live-coding examples (first piece, patterns, motifs, setlist,
    sound, sweeps, twelve-tone) stay loops, as they are for playing with.
  - `tests/ending.rs` checks each example that ends: no sound after its
    end, something sounding in its last bars, every part heard, and its
    form written in its header.
- **A fix found on the way.** `mostrar 200 Hz * (compasso mod 4 + 1)`
  wrote its label without the last parenthesis: the label now comes from
  the text the expression was read from, not from its span.
