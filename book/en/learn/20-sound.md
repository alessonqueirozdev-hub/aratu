# Sounds and effects

So far each part played with the sound Aratu chose for it. Now you choose:
a piano, a steel-string guitar, a slap bass, a synthesizer. And you send
the sound through effects, the way a guitarist runs the guitar through
pedals.

## A part's sound

Write the part's name, a colon and the sound's code:

```aratu
tempo: 100
bass: bass.slap
bass = | e2 E3 e2 E3 | a2 A3 a2 A3 |
```

In `bass.slap`, an upper-case note is the *pop*: the string pulled so it
snaps. The codes have two parts, the family and the instrument:

| Family | Some sounds |
|---|---|
| keyboards | `piano.grand`, `piano.upright`, `piano.honky_tonk`, `keys.epiano`, `keys.rhodes`, `keys.organ`, `organ.gospel`, `keys.accordion`, `keys.harpsichord` |
| mallets and bells | `mallets.marimba`, `mallets.vibraphone`, `mallets.celesta`, `mallets.steelpan`, `mallets.mbira`, `mallets.music_box`, `bells.tubular`, `bells.church` |
| plucked strings | `guitar.nylon`, `guitar.steel`, `guitar.flamenco`, `guitar.cavaquinho`, `guitar.banjo`, `world.oud`, `world.sitar`, `harp` |
| bowed strings | `strings.violin`, `strings.viola`, `strings.cello`, `strings.bass`, `strings.section`, `strings.violin_pizz`, `strings.rabeca`, `strings.section_swell` |
| basses | `bass.finger`, `bass.slap`, `bass.fretless`, `bass.808`, `bass.dub`, `bass.acid`, `bass.squelch`, `bass.synth`, `bass.fm` |
| winds | `flute`, `flute.pan`, `flute.pife`, `clarinet`, `sax`, `sax.smooth`, `trumpet`, `trumpet.muted`, `trombone`, `sax.tenor`, `recorder.alto` |
| voices | `choir.aah`, `choir.ooh`, `choir.whisper`, `voice.solo`, `voice.opera`, `voice.chop` |
| synthesizers | `synth.saw`, `synth.pad`, `synth.supersaw`, `lead.theremin`, `lead.80s`, `pad.warm_slow`, `pluck.soft`, `brass.fat`, `fx.storm`, `poly.reese`, `poly.string_machine` |
| drum kits | `drums.kit`, `drums.808`, `drums.909`, `drums.lofi`, `drums.jazz`, `drums.rock`, `drums.samba`, `drums.maracatu`, `drums.acoustic`, `drums.alesson` |

Open the **Sounds** panel, beside the messages in Play, to hear each one
and put its code in the text with a click. They all play through
**Manguebyte**, the audio engine of Aratu's ecosystem.

> Change `bass.slap` to `bass.808` and then to `guitar.steel`. The notes
> stay the same; the instrument changes.

The `poly.` codes are the ready sounds of Manguebyte's polyphonic
synthesizer: more than sixty, from pads and leads to basses, plucks, stabs
and effects such as `poly.riser`. The electronic kits copy famous machines
(`drums.808`, `drums.909`, `drums.606`, `drums.cr78`) and styles
(`drums.trap`, `drums.house`, `drums.techno`, `drums.dnb`, `drums.lofi`);
the drums have the same names in all of them, so changing the kit does not
change the rhythm. Bowed strings, winds and the choir are modelled as they
play, with nothing to download.

The **Sounds** panel arranges everything in **categories** (the families of
the table) that open with a click, and inside them in **groups**: in the
keyboards, the pianos, the electric keys, the organs and the reeds; in the
drum kits, the electronic ones, the acoustic ones and the Brazilian
percussion. Aratu remembers which ones you left open. The search looks in all
of them at once and opens the ones that find something.

Beyond the base sounds there are ready variations, made from what the engine
already does, with nothing to download: `piano.lofi`, `organ.gospel`,
`keys.accordion`, `guitar.viola_caipira`, `strings.rabeca`, `flute.pife`,
`drums.samba`, `drums.maracatu`, `lead.theremin`, `pad.warm_slow`,
`bass.dub`. Some carry effects of their own (the accordion's chorus, the
tape of `drums.lofi_tape`); the instruments of the world (`world.oud`,
`world.koto`, `world.sitar`) are modelled approximations, not recordings.

```aratu
tempo: 96
accordion: keys.accordion
bass: bass.pick
accordion = | [c4 e4 g4] _ _ _ | [f4 a4 c5] _ _ _ |
bass = | c2 _ g2 _ | f2 _ c2 _ |
```

> Change `drums: drums.808` to `drums.909` and then to `drums.lofi` in a
> rhythm of yours. Then put the melody on a `flute` and on a
> `strings.violin`.

## The effects chain

After the sound, arrows carry the signal through effects, from left to
right, like a pedalboard:

```aratu
tempo: 100
bass: synth.saw -> lowpass -> reverb
bass = | c2 _ c2 eb2 | f2 _ g2 bb1 |
```

| Effect | What it does |
|---|---|
| `lowpass` | muffles the highs, like putting a hand in front of your mouth |
| `highpass` | takes out the lows, like a small radio |
| `eq` | raises or lowers the bass, middle and treble |
| `drive` | distorts, like an amplifier turned all the way up |
| `tube` | warms and saturates, like a valve amplifier |
| `bitcrush` | the sound of an old video game |
| `compressor` | evens out the volume, the loud and the soft |
| `chorus` | doubles the sound, which turns wide and bright |
| `flanger`, `phaser` | the sound "flying", like a passing plane |
| `tremolo` | the volume pulsing |
| `autopan` | the sound moving from one speaker to the other |
| `delay` | echo |
| `reverb` | the sound in a room, a church, a hall |
| `formant` | a vowel in the sound, A E I O U, as a mouth shapes it |
| `tape` | a tape recorder: warm saturation and a pitch that wavers |
| `ringmod` | metallic, like a bell, the sound multiplied by a tone |
| `freqshift` | every partial moved by the same hertz: out of tune on purpose |
| `transient` | sharpens or softens the attack of each note |
| `multiband` | a compressor for the lows, the mids and the highs apart |
| `widener` | opens the sound out between the speakers |
| `granular` | breaks the sound into small grains and scatters them |

## Numbers become knobs

Each effect has its numbers, written as `part.effect.number`. And each
number gets a round button, a knob, beside it: drag it up or down and the
sound changes at once.

```aratu
tempo: 100
bass: synth.saw -> lowpass -> delay
bass = | c2 _ c2 eb2 | f2 _ g2 bb1 |
bass.lowpass.cutoff = 800 Hz
bass.lowpass.resonance = 0.3
bass.delay.mix = 0.25
```

A part's numbers can also go in a block with its name, so you do not
repeat the name:

```aratu
tempo: 100
bass: synth.saw -> lowpass -> delay
bass = | c2 _ c2 eb2 | f2 _ g2 bb1 |
bass {
  lowpass.cutoff = 800 Hz
  delay.time = 375 ms
  delay.feedback = 0.4
}
```

The numbers used most:

| Number | What it is |
|---|---|
| `lowpass.cutoff`, `highpass.cutoff` | where the filter cuts, from 20 to 20000 Hz |
| `lowpass.resonance` | a peak at the cutoff, from 0 to 1 |
| `drive.amount` | how much it distorts, from 0 to 36 dB |
| `chorus.mix`, `delay.mix` | how much of the effect you hear, from 0 to 1 |
| `delay.time` | the time of the echo, in s or ms |
| `delay.feedback` | how many times the echo comes back, from 0 to almost 1 |
| `tremolo.rate` | how many times a second the volume pulses |

The manual has the whole list. The cutoff knob turns on a frequency scale,
the way the ear hears; hold Shift for finer steps.

## Equalizer and tube

Beside `eq`, `tube`, `drive`, `lowpass` and `highpass` in a chain, the
editor draws a small curve that shows what the effect does, and it moves
as you turn the knobs. The `eq`'s is the equalizer's response: the lows
on the left, the highs on the right, up what is boosted. Click it and the
equalizer opens large: drag the points of the lows, the mids and the
highs, and the numbers are written in the code. The mouse wheel on the
mids' point narrows or widens the band.

```aratu
tempo: 96
guitar: guitar.steel -> eq -> tube -> reverb
guitar = | e3 g3 a3 g3 | e3 _ d3 _ |
guitar.eq.low_gain = -6 dB
guitar.eq.mid_gain = 4 dB
guitar.eq.mid_freq = 900 Hz
guitar.tube.drive = 12 dB
```

The tube is Manguebyte's drive set up as a valve: a curve that rounds the
top of the wave off sooner than the bottom, as a valve does, which adds
the even harmonics that sound warm, a little gain and the level brought
back down. Its
numbers are `tube.drive` (0 to 24 dB), `tube.output` and `tube.mix`. The
curve beside it shows how much the sound is flattened, and glows the
harder it is driven. The tube and the drive are the same stage, so a
chain uses one or the other.

## Tuning

A piano is tuned in twelve equal steps, but music was played for
centuries in other tunings, and other musics divide the octave in other
ways. The line `tuning:` chooses one for the whole piece:

```aratu
tempo: 72
key: D minor
tuning: meantone
organ: keys.organ -> reverb
organ = | d4+f4+a4 _ _ _ | a3+c#4+e4 _ _ _ |
```

| Write | What it is |
|---|---|
| `tuning: werckmeister iii` | a Baroque temperament: every key has a colour of its own |
| `tuning: meantone` | the Renaissance's: pure thirds in the nearby keys |
| `tuning: just` | pure intervals from the tonic |
| `tuning: pythagorean`, `kirnberger iii`, `vallotti`, `young` | other historical temperaments |
| `tuning: 19-edo`, `tuning: 24-edo` | the octave in 19, or 24, equal steps; 24 gives quarter tones |
| `tuning: A = 415 Hz` | twelve equal steps with A at 415 Hz, Baroque pitch |

A temperament starts from the tonic of the piece's `key:`; `in D` gives it
another (`tuning: just in D`), and a pitch goes after a comma:
`tuning: werckmeister iii, A = 415 Hz`. With equal steps each key is one
step, so in `19-edo` from `c4` to `c#4` is a nineteenth of an octave. The
notes are written as always; only their pitch changes. Drums have no
tuning.

> Play a chord on `keys.harpsichord` with `tuning: meantone` and then with
> `tuning: 24-edo`, and listen to the thirds.

## A number that changes at a bar

Like any change, a number can change at a bar:

```aratu
tempo: 100
bass: synth.saw -> lowpass
bass = | c2 c3 c2 c3 |
bass.lowpass.cutoff = 400 Hz
at bar 3: bass.lowpass.cutoff = 3000 Hz
```

## Exercises

These exercises also check the **sound**: the instrument, the effects and
the numbers.

Make the bass play with the slap bass, `bass.slap`.

```aratu exercise sound=1
bass: synth.saw
bass = | e2 E3 e2 E3 |
```

```aratu answer
bass: bass.slap
bass = | e2 E3 e2 E3 |
```

Put a delay in the keys' chain, after the chorus.

```aratu exercise sound=1
keys: keys.epiano -> chorus
keys = | c4+e4+g4 _ _ _ |
```

```aratu answer
keys: keys.epiano -> chorus -> delay
keys = | c4+e4+g4 _ _ _ |
```

Muffle the synthesizer: the lowpass cutoff at 600 Hz.

```aratu exercise sound=1
bass: synth.saw -> lowpass
bass = | c2 _ c3 _ |
bass.lowpass.cutoff = 5000 Hz
```

```aratu answer
bass: synth.saw -> lowpass
bass = | c2 _ c3 _ |
bass.lowpass.cutoff = 600 Hz
```

Put the guitar through a tube, with 12 dB of drive.

```aratu exercise sound=1
guitar: guitar.steel -> reverb
guitar = | e3 g3 a3 g3 |
```

```aratu answer
guitar: guitar.steel -> tube -> reverb
guitar = | e3 g3 a3 g3 |
guitar.tube.drive = 12 dB
```

Tune the harpsichord in Werckmeister III.

```aratu exercise sound=1
harpsichord: keys.harpsichord
harpsichord = | c4 e4 g4 c5 |
```

```aratu answer
tuning: werckmeister iii
harpsichord: keys.harpsichord
harpsichord = | c4 e4 g4 c5 |
```

Make the synthesizer say O: a formant filter on the vowel 3.

```aratu exercise sound=1
lead: synth.saw -> reverb
lead = | a3 c4 e4 c4 |
```

```aratu answer
lead: synth.saw -> formant -> reverb
lead = | a3 c4 e4 c4 |
lead.formant.vowel = 3
```
