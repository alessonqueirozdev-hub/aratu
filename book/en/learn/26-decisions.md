# Decisions

Until now, the music repeats the same way, or changes at a bar you mark.
With `if`, it **decides**: at each bar, Aratu looks at a condition and plays
one thing or another. The condition may look at the bar, the round, the
section playing, or toss a coin.

## If

`if`, a condition and `:`; then what happens when it holds:

```aratu
pattern base { hh = cc cc cc cc; bd = b - b - }
pattern fill { sd = ss ss SS SS }
play base
if bar mod 4 == 0: play fill
```

`bar mod 4 == 0` holds at bars 4, 8, 12…: the fill plays there, and the
base everywhere else. To compare, write `==`, two signs; a single `=` names
or sets.

## Else

After `else:` comes what happens when the condition does **not** hold:

```aratu
pattern base { hh = cc cc cc cc; bd = b - b - }
pattern crash { cr = x - - - }
pattern claps { cp = - p - p }
play base
if even(bar): add crash else: add claps
```

`even(bar)` holds at even bars; `odd(loop)` on odd rounds. For more than one
line, use blocks:

```aratu
pattern base { hh = cc cc cc cc; bd = b - b - }
pattern crash { cr = x - - - }
pattern claps { cp = - p - p }
play base
if even(bar) {
  add crash
} else {
  add claps
}
```

## Comparing and joining

| Write | Holds when |
|---|---|
| `a == b`, `a != b` | they are equal, they differ |
| `a < b`, `a > b`, `a <= b`, `a >= b` | smaller, greater, smaller or equal, greater or equal |
| `c1 and c2`, `c1 or c2`, `not c` | both hold, one holds, the condition does not hold |
| `even(x)`, `odd(x)` | the number is even, is odd |

Brackets group: `if bar > 4 and (even(bar) or bar == 5):`. Only things of
one kind compare: numbers with numbers, notes with notes.

## The section and chance

`section` is the name of the section playing, in a form:

```aratu
pattern crash { cr = x - - - }
section verse { bass = | a2 _ e2 _ | }
section chorus { bass = | f2 _ c3 _ | }
form: verse chorus
if section == chorus: add crash
```

`chance 30%` holds in three bars out of ten, drawn from the `seed`: the same
piece decides the same way each time it plays from the start.

```aratu
seed 3
pattern base { hh = cc cc cc cc; bd = b - b - }
pattern crash { cr = x - - - }
play base
if chance 30%: add crash
```

## Inside a bar

An `if` also chooses beats, to the end of the bar; both ways take the same
beats:

```aratu
key: C major
melody = | c4 _ if odd(loop): e4 g4 else: g4 e4 |
```

On odd rounds, C E G; on even ones, C G E. Here `loop` counts the line's
rounds, and `beat` is the beat of the bar where each note falls.

## `every` is a shortcut

`every 4 bars: play fill` is the same as `if bar mod 4 == 0: play fill`, and
`every 4 bars, first:` is `if bar mod 4 == 1:` (with one-bar patterns). The
shortcut is shorter; the rule shows what it does, and can decide in other
ways.

## Exercises

Make the fill play every 4 bars, with `if`.

```aratu exercise bars=8
pattern base { hh = cc cc cc cc; bd = b - b - }
pattern fill { sd = ss ss SS SS }
play base
at bar 4: play fill once
```

```aratu answer
pattern base { hh = cc cc cc cc; bd = b - b - }
pattern fill { sd = ss ss SS SS }
play base
if bar mod 4 == 0: play fill
```

On odd bars, add the claps.

```aratu exercise bars=4
pattern base { hh = cc cc cc cc; bd = b - b - }
pattern crash { cr = x - - - }
pattern claps { cp = - p - p }
play base
if even(bar): add crash
```

```aratu answer
pattern base { hh = cc cc cc cc; bd = b - b - }
pattern crash { cr = x - - - }
pattern claps { cp = - p - p }
play base
if even(bar): add crash else: add claps
```

The crash should play only on odd bars after bar 4.

```aratu exercise bars=8
pattern base { hh = cc cc cc cc; bd = b - b - }
pattern crash { cr = x - - - }
play base
if bar > 4: add crash
```

```aratu answer
pattern base { hh = cc cc cc cc; bd = b - b - }
pattern crash { cr = x - - - }
play base
if bar > 4 and odd(bar): add crash
```

On even rounds, play G E instead of E G.

```aratu exercise bars=2
key: C major
melody = | c4 _ e4 g4 |
```

```aratu answer
key: C major
melody = | c4 _ if odd(loop): e4 g4 else: g4 e4 |
```

The crash should play only in the chorus.

```aratu exercise bars=2
pattern crash { cr = x - - - }
section verse { bass = | a2 _ e2 _ | }
section chorus { bass = | f2 _ c3 _ | }
form: verse chorus
add crash
```

```aratu answer
pattern crash { cr = x - - - }
section verse { bass = | a2 _ e2 _ | }
section chorus { bass = | f2 _ c3 _ | }
form: verse chorus
if section == chorus: add crash
```
