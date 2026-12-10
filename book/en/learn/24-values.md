# Values and sums

Until now, every note and every number was written where it plays. When
the same note appears in many places, changing the music means changing
all of them. A **value** gives a name to a number, a note or a length, and
**sums** make music with them: two degrees up, half as much, counting the
rounds.

## A value

`let` gives a value a name. From then on, the name stands for it:

```aratu
key: A minor
tempo: 96
let root = a2
bass = | root _ root+4 _ | root+5 _ root+4 _ |
```

The bass plays `a2 _ e3 _ | f3 _ e3 _`. Change `a2` to `d2` while the
music plays: the whole bass changes at the next bar, and nothing starts
over. A number written in a `let` gets a knob in the editor; turning it
changes every place that uses the value.

> In a value, a note needs its octave: `a2`, not `a`. And the name may not
> be a note's (`mi`), one of Aratu's words (`tempo`), or a part's or a
> line's of the piece.

## Degrees and semitones

After a value's name, `+2` moves **two degrees** up the key's scale, as a
motif does (`riff+2`), and `+2 st` moves **two semitones**:

```aratu
key: C major
let root = c4
melody = | root root+2 root+4 root+2st |
```

It plays C, E, G (two and four degrees up) and D (two semitones). A number
alone in a bar is a degree, as in `| 1 3 5 |`, so `let step = 5` and
`| step |` play the fifth degree.

## Sums with numbers

A value may be a sum: `+` adds, `-` subtracts, `*` multiplies, `/`
divides, and brackets change the order. Sums are done with exact
fractions: `1/3` is a third.

```aratu
tempo: 110
let level = 0.8
bass = | c2 _ g1 _ |
piano = | c4+e4+g4 _ _ _ |
bass.volume = level - 0.1
piano.volume = level / 2
```

The bass is at 0.7 and the piano at 0.4. Turn the knob of the `0.8`: both
change together.

## Lengths

A length is a value too, with its unit: `bars`, `beats`, `eighths` or
`sixteenths`.

```aratu
tempo: 90
let step = 1 eighth
melody = | e4 g a _ | g e d _ |
melody.echo step * 3 x2
```

Each note comes back three eighths later, twice. Add lengths of the same
unit (`1 beat + 2 beats`); `1 beat + 2` asks for the unit.

## Values that change with the music

Three words read the music as it plays:

| Word | What it is |
|---|---|
| `bar` | the bar's number, from 1 |
| `loop` | the round of the line (or the pattern, or the section), from 1 |
| `beat` | the beat of the bar where the note falls, from 1 |

> **Two `loop`s.** In a sum, `loop` counts the rounds. After a moving
> parameter, `, loop` means something else: start the motion again (the
> manual's chapter *Numbers that move*; in Portuguese, `, volta em 2
> tempos` is its way back). Aratu tells which by where the word is.

`mod` gives the remainder of a division, and makes a number go round in a
circle: `bar mod 4` goes 1, 2, 3, 0, 1, 2…

```aratu
key: C major
motif riff = [e4 d c d]
let target = c4 + loop mod 4
melody = | riff riff riff target |
```

The last beat moves up a degree each time round and, on the fourth, comes
back to C.

```aratu
tempo: 124
bass = | c2 c2 c3 c2 |
bass.lowpass.cutoff = 200 Hz * (bar mod 4 + 1)
```

The bass's filter opens in steps, one each bar: 400, 600, 800 and 200 Hz,
and again.

> `every 4 bars: play fill` is a sum with `bar`: the fill plays when
> `bar mod 4` is 0.

## Exercises

Change the bass's root to `d2`, touching one place only.

```aratu exercise
key: A minor
let root = a2
bass = | root _ root+4 _ | root+5 _ root+4 _ |
```

```aratu answer
key: A minor
let root = d2
bass = | root _ root+4 _ | root+5 _ root+4 _ |
```

Make the melody climb the scale: the root, one degree up, two and three.

```aratu exercise
key: C major
let root = c4
melody = | root root root root |
```

```aratu answer
key: C major
let root = c4
melody = | root root+1 root+2 root+3 |
```

The second note should be a semitone above the root, not a degree.

```aratu exercise
let root = c4
melody = | root _ root+1 _ |
```

```aratu answer
let root = c4
melody = | root _ root+1st _ |
```

Make the echo come three eighths after each note, with a sum and without
changing the value.

```aratu exercise bars=2
tempo: 90
let step = 1 eighth
melody = | e4 g a _ |
melody.echo step x2
```

```aratu answer
tempo: 90
let step = 1 eighth
melody = | e4 g a _ |
melody.echo step * 3 x2
```

Make the note start on C4 the first time round, move up a degree each
time round and start over after four rounds.

```aratu exercise bars=8
key: C major
let target = c4
melody = | target _ _ _ |
```

```aratu answer
key: C major
let target = c4 + (loop - 1) mod 4
melody = | target _ _ _ |
```

## Seeing values as it plays

`show` writes a value in the editor's console (the *Console* tab) while
the piece plays, without changing any sound. It is for checking a sum:

```aratu
key: C major
let root = a2
let step = 2 beats
bass = | root _ root+2 _ |
show root + 2
show step * 2
```

The console shows `root + 2 = c3` and `step * 2 = 4 beats` once only,
because those values do not change. A value that changes with the music
comes up at every bar:

```aratu
tempo: 124
bass = | c2 c2 c3 c2 |
bass.lowpass.cutoff = 200 Hz * (bar mod 4 + 1)
show 200 Hz * (bar mod 4 + 1)
```

`show` alone shows the bar's number, and the section when the piece has a
form. In Portuguese it is `mostrar`; in Spanish, `muestra`.
