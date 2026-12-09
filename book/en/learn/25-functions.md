# Functions and loops

A motif keeps an idea; with **parameters**, it keeps an idea that changes
with what you ask of it: the same rise from C, from D or from E. And a
**loop** writes the same thing many times, changing a number each time
round. Both save writing and show the idea behind the music.

## Motifs with parameters

In brackets after the name come the parameters. Inside the motif, each is a
value; whoever calls it gives the value:

```aratu
key: C major
motif rise(n) = [n n+1 n+2 n+1]
melody = | rise(c4) rise(d4) rise(e4) rise(c4) |
```

`rise(d4)` plays D, E, F, E. A motif may have several parameters, separated
by commas, and the value may be a sum: `pair(root+2, 4)`. Calling with too
few or too many values is a mistake that says how many the motif takes.

> A motif cannot use itself, not even through other motifs: Aratu shows the
> circle (`there → back → there`), and the piece always finishes being read.

## Patterns with parameters

A pattern may have parameters too. Each call is a pattern of its own:

```aratu
key: C major
pattern rise(target) { m = | target target+1 target+2 target+3 | }
play rise(c4), rise(g4)
```

A pattern's values are fixed: it is put together once for them.

## The order of moves

A motif's moves are done from left to right, like a recipe. `riff+2.inv`
moves two degrees up and then inverts; `riff.inv+2` inverts and then moves
up. They sound different:

```aratu
key: C major
motif riff = [e4 d c]
melody = | riff+2.inv riff.inv+2 - - |
```

A move that reads the music comes last: `riff+loop` moves a degree up each
time round.

## Loops in a bar

`for i in 0 to 3:` repeats what comes after it, inside the bar, with `i`
being 0, 1, 2 and 3:

```aratu
key: C major
melody = | for i in 0 to 3: c4+i |
```

It is the same as `| c4 d4 e4 f4 |`. With `for each`, the loop goes through
the items of a list:

```aratu
melody = | for each note in [c4 e4 g4 c5]: note |
```

The loop goes to the end of the bar, and may come after other beats:
`| g4 for i in 3 to 1: c4+i |`.

## Loops of statements

At the start of a line, a loop repeats a statement (after `:`) or a block
(in `{ }`):

```aratu
pattern base { hh = cc cc cc cc; bd = b - b - }
pattern fill { sd = ss ss SS SS }
play base
for i in 1 to 3: at bar i * 4: play fill once
```

The fill plays at bars 4, 8 and 12. A loop's bounds are fixed (numbers,
sums, `let` values), and every loop has a limit on its rounds: the piece
never hangs.

## Every N beats

A parameter that moves may start again every so many beats:

```aratu
tempo: 120
pad = | a3+c4+e4 _ _ _ |
every 2 beats: pad.lowpass.cutoff = 300 Hz -> 3000 Hz over 1 beat
```

The filter opens over one beat, stays open over the other, and starts
again.

## Exercises

Make each beat start a degree higher: C, D, E and F.

```aratu exercise
key: C major
motif rise(n) = [n n+1 n+2 n+1]
melody = | rise(c4) rise(c4) rise(c4) rise(c4) |
```

```aratu answer
key: C major
motif rise(n) = [n n+1 n+2 n+1]
melody = | rise(c4) rise(d4) rise(e4) rise(f4) |
```

Write the scale from C to F with a loop, in one bar.

```aratu exercise
key: C major
melody = | c4 c4 c4 c4 |
```

```aratu answer
key: C major
melody = | for i in 0 to 3: c4+i |
```

Play the C chord, note by note, with `for each`.

```aratu exercise
melody = | c4 _ _ _ |
```

```aratu answer
melody = | for each note in [c4 e4 g4 c5]: note |
```

Make the fill play at bars 4, 8 and 12 with a loop.

```aratu exercise bars=12
pattern base { hh = cc cc cc cc; bd = b - b - }
pattern fill { sd = ss ss SS SS }
play base
at bar 4: play fill once
```

```aratu answer
pattern base { hh = cc cc cc cc; bd = b - b - }
pattern fill { sd = ss ss SS SS }
play base
for i in 1 to 3: at bar i * 4: play fill once
```

Move the motif up two degrees before inverting it, not after.

```aratu exercise
key: C major
motif riff = [e4 d c]
melody = | riff.inv+2 _ _ _ |
```

```aratu answer
key: C major
motif riff = [e4 d c]
melody = | riff+2.inv _ _ _ |
```
