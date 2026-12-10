# Aratu and the BNCC Computação

How the Portuguese course (`book/pt/learn`) meets the four concepts of
computational thinking in the *Normas sobre Computação na Educação Básica –
Complemento à BNCC* (BNCC Computação, Parecer CNE/CEB nº 2/2022 and
Resolução CNE/CEB nº 1/2022), axis *Pensamento Computacional*:

- **Abstração** (abstraction): keeping what matters and naming it, so the
  detail can be left aside: a bar, a pattern, a motif, a value, a function.
- **Decomposição** (decomposition): splitting a whole into parts that can
  be made one at a time: a piece into lines, parts, sections and bars.
- **Reconhecimento de padrões** (pattern recognition): seeing what repeats
  or varies by a rule: a groove, a sequence, a repeat, a round.
- **Algoritmos** (algorithms): an ordered, exact series of steps that a
  machine follows: the text the computer plays, with repetition, choices
  and sums.

The Aratu course was written for music lessons in the 7th grade (*7º
ano*). It is not a computing course with music
as decoration: each lesson teaches music, and the computing is in how the
music is written.

## About the codes of the habilidades

The BNCC Computação gives each habilidade a code (`EF07CO01` and so on, by
grade). **None of the codes below were checked against the official
document**: it could not be read when this file was written (the Ministry
of Education's site did not answer). Every place where a code belongs says
*código a conferir*, to be filled in from the official text (CNE/MEC,
2022) before this table is shown to a school. Codes are never guessed here.

## Teaching levels

The editor has four teaching levels (chosen by the teacher in the
*Mensagens* tab, kept per viewer, never written in the piece; the piece
plays the same at every level). A construct from a later level gets a
gentle note naming the level and the lesson that brings it, and its words
stay uncoloured until then.

| Level | What it brings | Lessons |
|---|---|---|
| 1. Notação | bars, beats, drums, notes, chords, form, motifs, repeats, sound | 0–23 |
| 2. Nomes e repetição | `seja`, `mostrar`, loops (`para`), `a cada N tempos` | 24, 25 |
| 3. Valores e funções | sums (`+ - * / mod`), `compasso`, `volta`, `tempo`, `seção`, parameters | 24, 25 |
| 4. Decisões | `se`, `senão`, comparisons, `e`, `ou`, `não`, `acaso` | 26 |

## Lesson by lesson

Concepts: **A** abstração, **D** decomposição, **P** reconhecimento de
padrões, **G** algoritmos. A capital letter is the lesson's main concept, a
small one a concept it also works on.

| Lesson | Title | Concepts | What the student does that is computational | Habilidade |
|---|---|---|---|---|
| 00 | Bem-vindo ao Aratu | G, d | writes a first exact instruction and hears the computer follow it; one line per instrument | código a conferir |
| 01 | O compasso e o andamento | A, g | the bar as a unit; a space separates beats: a rule of the notation the machine reads exactly | código a conferir |
| 02 | Dividindo o tempo | D, a | divides a beat into equal parts by writing symbols together; `_` and `-` as symbols with one meaning | código a conferir |
| 03 | A bateria | D, p | splits a groove into one line per drum; letters stand for sounds | código a conferir |
| 04 | Silêncios e pausas longas | A | a whole silent bar written as one symbol | código a conferir |
| 05 | Compassos compostos e irregulares | D, p | groups beats in 2+2+3; sees the same pulse divided differently | código a conferir |
| 06 | Percussão brasileira | P, d | recognises baião and samba as patterns of strokes; one line per instrument | código a conferir |
| 07 | Notas e melodias | A | a note as a name and an octave; the octave kept until it changes (a state) | código a conferir |
| 08 | Ritmo na melodia | D, a | separates pitch from duration; ties and long lines | código a conferir |
| 09 | Cifras e batidas de violão | A, p | a chord symbol stands for several notes; a strum as a pattern | código a conferir |
| 10 | Harmonia pelo grau | A, P | degrees instead of notes: the same progression in any key (generalisation) | código a conferir |
| 11 | Dinâmica e articulação | A | marks that change how notes are played, applied to a whole part | código a conferir |
| 12 | Repetições e saltos | G, P | repeat signs, first and second endings, D.C. and D.S.: the order of execution is not the order of writing | código a conferir |
| 13 | Seções e forma | D, A | splits a song into named sections and orders them in a form | código a conferir |
| 14 | Motivos, sequências e séries | A, P | names a motif and reuses it; sequences, inversion and retrograde as rules applied to it; twelve-tone rows | código a conferir |
| 15 | Andamento: rit, accel, fermata e anacruse | G | a change that happens at an exact point and lasts a set time | código a conferir |
| 16 | Expressão: swing, rubato e humanize | A | one parameter changes the feel of a whole part | código a conferir |
| 17 | Tocar ao vivo | G, d | patterns switched while the program runs; changes that take effect at the next bar | código a conferir |
| 18 | Mudanças no lugar certo | G | instructions at a bar, at a beat, for a stretch of bars: events in time | código a conferir |
| 19 | O acaso | G, p | random choices with a seed: the same "chance" again, so the result can be reproduced | código a conferir |
| 20 | Sons e efeitos | D, a | a chain of effects as steps in order; numbers that become knobs | código a conferir |
| 21 | Números que se movem | G | a value that goes from one number to another over a time | código a conferir |
| 22 | A mixagem da obra inteira | D | each part placed in the mix; effects for all | código a conferir |
| 23 | Projeto: um maracatu | D, A, P, G | builds a whole piece step by step: pulse, alfaias, caixa, gonguê, form, mix | código a conferir |
| 24 | Valores e contas | A, G | names values (`seja`), computes with them (`+`, `*`, `mod`), reads the bar and the round as they change, and checks a sum with `mostrar` | código a conferir |
| 25 | Funções e laços | A, G, P | motifs and patterns with parameters (functions); loops that write bars and statements (`para`); the order of moves | código a conferir |
| 26 | Decisões | G, A | conditions (`se`, `senão`), comparisons, `e`/`ou`/`não`, chance and the section: the program chooses as it plays | código a conferir |

## What is still to do

- Fill in the habilidade codes from the official document, lesson by
  lesson, and replace each *código a conferir*.
- The BNCC Computação also has the axes *Mundo Digital* and *Cultura
  Digital*. Lessons 17 (playing live), 20 (sound) and 22 (mix) touch them
  (how a computer makes and processes sound, sharing a piece), but they are
  not mapped here.
- The BNCC's area of *Arte* (Música), which the course meets first, is not
  in this file.
