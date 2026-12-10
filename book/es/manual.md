# El manual de Aratu

Aratu se escribe como piensa un músico: en compases, tiempos, figuras,
acordes y palabras de la partitura. Quien lee un cifrado y cuenta un compás
puede leer una pieza en Aratu. Este manual describe todo el lenguaje; el
curso **Aprender** lo enseña paso a paso. Cada ejemplo de aquí se puede
escuchar y cambiar. Para quien programa, [**Por dentro**](#/por-dentro) da
nombre técnico a cada cosa y muestra qué hace la computadora con el texto.

## 1. Una primera pieza

```aratu
meter: 4/4
tempo: 96
key: A minor

drums {
  hh = cc cc co cc
  bd = b - b -
  sd = - s - s
}

bajo = | la2 _ mi2 _ | fa2 _ do3 _ |

guitarra {
  chords = | Am | F | C G | G |
  strum  = D du -u du
}
```

Las primeras líneas dan el marco de la pieza: indicación de compás, tempo y
tonalidad. Después viene cada parte. No hay `main`, ni llaves que cerrar
antes de que suene la música, ni palabras que solo existen para la
computadora. `//` empieza un comentario.

## 2. Ritmo: los tiempos y sus partes

Tres reglas describen todo ritmo dentro de un compás.

**Regla 1. Un espacio separa los tiempos.** Una línea en 4/4 tiene cuatro
grupos. Si un compás tiene el número equivocado de tiempos, Aratu lo dice
con esas palabras: *"el compás 2 de `bajo` tiene 5 tiempos, pero la
indicación de compás es 4/4"*.

**Regla 2. Los símbolos escritos juntos dividen el tiempo en partes
iguales.**

| Escrito | En un tiempo |
|---|---|
| `c` | una negra |
| `cc` | dos corcheas |
| `cccc` | cuatro semicorcheas |
| `ccc` | un tresillo de corcheas |
| `ccccc` | un quintillo |

**Regla 3. `_` hace que el sonido anterior dure una parte más; `-` es un
silencio.**

| Ritmo en un tiempo | Escrito |
|---|---|
| semicorchea, semicorchea, corchea | `ccc_` |
| semicorchea, corchea, semicorchea | `cc_c` |
| corchea, semicorchea, semicorchea | `c_cc` |
| corchea con puntillo, semicorchea | `c__c`, o el atajo `c.c` |
| silencio de corchea, corchea | `-c` |

Un `_` solo sostiene un tiempo entero, así que `c _` es una blanca y
`c _ _ _` una redonda. Un `_` al principio de un compás liga la nota del
compás anterior.

**Los silencios** siguen las mismas reglas: `-` ocupa una parte, como la
ocuparía una nota.

| Silencio | Escrito en 4/4 |
|---|---|
| un compás entero, en cualquier indicación | `\| - \|` |
| ocho compases | `\| - x8 \|` |
| de blanca | `- -` |
| de negra | `-` como un tiempo |
| de corchea | `-c` o `c-` |
| de semicorchea | `-ccc`, `c-cc` |
| de corchea con puntillo, luego semicorchea | `-__c` o `-.c` |

**Acentos.** Un símbolo en mayúscula se acentúa: `cC cc` acentúa el
contratiempo del tiempo 1.

**Barras.** `|` es la barra de compás, como en la partitura. Una línea puede
tener varios compases: `| cc cc | co cc |`. Una línea sin barras es un
compás.

**Grupos.** Los corchetes forman un grupo que ocupa una parte, y admiten
espacios dentro: `c[cc]` es una corchea y dos semicorcheas. El atajo `.`
vale `__`, así que `c.c` es `c__c`.

**Ritmos euclidianos.** Un símbolo seguido de dos números entre paréntesis
reparte ese número de golpes lo más por igual posible en ese número de
pasos: `b(3,8)` es `b- -b -- b-`, el tresillo, y `b(5,8)` es
`b- bb -b b-`, el cinquillo. Solo en su compás, se reparte por el compás
entero, en cualquier indicación de compás, como un silencio solo; junto a
otros tiempos es un tiempo, y `2[b(3,8)]` ocupa dos. Un tercer número lo
gira hacia después ese número de pasos, como `rotate`: `b(3,8,2)`. Las
marcas valen para todos los golpes (`S(2,4)`, `c(5,8)?`), y sirve en la
batería, los golpes de percusión, los rasgueos y las notas (`do2(3,8)`).

```aratu
drums {
  bd = b(4,16)
  hh = c(5,8,1)
  sd = - s - s
}
```

## 3. Compases compuestos, aditivos y grupos irregulares

El tiempo no siempre es una negra. Estas son las fórmulas en las que cambia
de tamaño o se agrupa de otra manera, y los grupos irregulares que atraviesan
tiempos.

**Compases compuestos.** En 6/8 el tiempo es una negra con puntillo, así que
`ccc ccc` es un compás de corcheas contado en dos, como cuenta un músico.

```aratu
meter: 6/8
tempo: 70
hh = ccc ccc
bd = b__ b__
```

**Grupos irregulares de más de un tiempo.** Un número antes de los
corchetes dice cuántos tiempos ocupa el grupo: `2[do4 re mi]` son tres
notas en dos tiempos (el tresillo de negras) y `3[c c c c]`, cuatro en tres.

**Compases aditivos.** `meter: 7/8 = 2+2+3` dice cómo se agrupan las
corcheas. El compás se escribe con una palabra por grupo (`cc cc ccc`) o
una por corchea (`c c c c c c c`), y el tempo cuenta corcheas.

```aratu
meter: 7/8 = 2+2+3
tempo: 240
hh = cc cc ccc
bd = b  b  b
```

**Cambio de compás.** `at bar 17: meter 7/8`.

## 4. Batería

Cada pieza de la batería tiene una línea, y cada línea sigue las reglas del
ritmo. El símbolo decide el sonido, sea cual sea el nombre de la línea:

| Símbolo | Sonido |
|---|---|
| `c` | hi-hat cerrado |
| `o` | hi-hat abierto |
| `b` | bombo |
| `s` | caja |
| `r` | ride |
| `x` | crash |
| `t` | tom agudo |
| `m` | tom medio |
| `f` | tom de piso |
| `k` | aro (baqueta cruzada sobre la caja) |
| `p` | palmas |

```aratu
drums {
  hh = cc cc co cc
  bd = b - bb -
  sd = - s - S        // caja acentuada en el tiempo 4
}
```

Toda línea dentro de `drums { }` es de batería, igual que una línea llamada
`hh`, `bd`, `sd`, `cr`, `rd`, `ht`, `mt`, `ft`, `toms`, `rim`, `kick`,
`snare`, `hat`, `ride` o `crash` en cualquier lugar de la pieza, y también
con los nombres en español y portugués: `charles`, `bombo`, `caja`,
`platillo`, `aro`, `palmas`, `chimbal`, `bumbo`, `caixa`, `prato`; el bloque
también puede llamarse `batería`. Una línea llamada `surdo` es el surdo de
samba (ver la percusión más abajo); el tom de piso es la `f`. Un apóstrofo hace el golpe corto: `c'` es un
hi-hat seco. El hi-hat cerrado corta al abierto que todavía suena.

**Redoble.** Una tilde después del símbolo hace un redoble, como las rayitas
de trémolo en la partitura: golpes de fusa (ocho por tiempo) durante toda la
duración del golpe, con las manos alternando. `s~ _ _ S` es un redoble de
tres tiempos que cierra en un acento; con un regulador crece hasta la
próxima marca:

```aratu
drums {
  sd = p:s~< _ _ f:S
}
```

Vale para cualquier pieza (`f~` en el tom de piso, `x~` en el platillo) y
para notas, como trémolo: `do4~ _`. Un acento grave antes del símbolo pone
un toque suave del mismo tambor justo antes: `` `s `` es un flam y ``` ``s ```
un drag (mira el capítulo 9).

## 5. Percusión brasileña

Una línea con el nombre de un instrumento lee sus golpes, con las mismas
reglas de ritmo:

| Línea | Golpes |
|---|---|
| `pandeiro` (`pandero`) | `p` pulgar, `d` dedos, `t` palmada, `m` apagado |
| `zabumba` | `o` abierto, `m` apagado, `b` bacalhau (varilla) |
| `triángulo` | `o` abierto, `f` cerrado |
| `agogó` | `a` agudo, `g` grave |
| `surdo` | `o` abierto, `m` apagado |
| `tamborim`, `alfaia`, `gonguê` | `o` abierto, `m` apagado |
| `ganzá` | `s` |
| `cuíca` | `a` agudo, `g` grave |
| `cajón` | `b` grave, `t` golpe agudo |

```aratu
tempo: 120
pandeiro = pd td pd td
zabumba  = | o - -o m | o - b - |
triángulo = fo fo fo fo
```

La mayúscula acentúa y `(p)` es un golpe fantasma, como en la batería. Por
ahora estos sonidos se sintetizan en el navegador; las grabaciones vendrán
con el motor de Manguebyte.

## 6. Melodías

Las notas se escriben en minúscula, con la octava: `do4` (o `c4`) es el do
central. Sostenidos y bemoles van después del nombre: `fa#4`, `mib4`. En
letras: `f#4`, `eb4`. La mayúscula acentúa: `Do4`. Un apóstrofo hace la
nota corta, staccato: `do4'`.

```aratu
melodia = | do4 mi4 sol4 _ | la4 sol4 mi4 do4 |
```

La octava sigue hasta que cambia, así que `| do4 mi sol do5 |` es do4, mi4,
sol4, do5. Una nota escrita antes de cualquier octava vale octava 4, y Aratu
lo avisa.

Dos o más notas en el mismo tiempo van entre corchetes: `[re mi]` son dos
corcheas, `[si si]` dos corcheas de si, `[mib sol]` mi bemol y luego sol,
`[do4 _ _ re]` una corchea con puntillo y una semicorchea. Los silencios y
prolongaciones pueden ir pegados a la nota sin corchetes (`-mi4` es un
silencio y luego una corchea), pero dos notas no: `mib` se lee como mi
bemol, así que para dos notas Aratu pide los corchetes.

Las notas que suenan juntas se unen con `+`: `do4+mi4+sol4` es un acorde de
do mayor en un tiempo.

**Líneas largas.** Una línea que empieza con `|` sigue la línea de música
de arriba, así una melodía larga puede ocupar varias líneas:

```aratu
melodia = | do4 re mi fa | sol la si do5 |
          | si4 la sol fa | mi re do _ |
```

Los compases también pueden empezar en la línea de abajo del `=`:

```aratu
melodia =
  | do4 re mi fa | sol la si do5 |
  | si4 la sol fa | mi re do _ |
```

## 7. Acordes y rasgueos

Una secuencia de acordes se escribe como un cifrado, en una línea llamada
`chords`. La regla de la división vale un nivel más arriba: los acordes que
comparten un compás lo dividen por igual.

```aratu
chords = | Am | F | C G | Am _ _ G |
```

C y G se quedan con medio compás cada uno; Am dura tres tiempos y G uno. Las
divisiones deben caer en los tiempos: tres acordes en un compás de 4/4 lo
dividirían entre los tiempos, así que Aratu pide que digas cuánto dura cada
uno.

Los acordes se escriben como siempre: `Am`, `F`, `G7`, `Cmaj7`, `Dm7b5`,
`E/G#`, y también con la escritura brasileña: `C7M`, `Bº`, `G7(b9)`. Valen
además `C6/9`, `E7alt` y el cifrado con do-re-mi: `Lam`, `Sol7`, `Fa#m7`,
`Do/Mi`. `N.C.` (o `-`) es un compás sin acorde.

**El rasgueo.** Una línea llamada `strum` usa las reglas del ritmo con
símbolos de guitarra:

| Símbolo | Significado |
|---|---|
| `d` | rasgueo hacia abajo |
| `u` | rasgueo hacia arriba |
| `m` | rasgueo apagado |
| `g` | golpe en la tapa (flamenco), sin las cuerdas |
| `t` | hacia abajo con golpe, todo junto |
| `-` | la mano pasa sin tocar |
| `_` | deja sonar |
| mayúscula | rasgueo acentuado |

```aratu
guitarra {
  chords = | Am | F | C G | G |
  strum  = D du -u du
}
```

El rasgueo se repite en cada compás y los acordes cambian solos. Hacia
abajo, las cuerdas suenan de la grave a la aguda, unos milisegundos una
después de otra; hacia arriba, de la aguda a la grave; los acentos golpean
más fuerte y más rápido. Sin rasgueo, los acordes suenan enteros, como un
teclado.

**El arpegiador.** Una línea llamada `arp` junto a los acordes toca sus
notas una a una, en pasos, mientras dura cada acorde; los acordes entonces
solo suenan a través de ella, como a través de un rasgueo. Dice el camino,
los pasos y, si son más de una, las octavas: `arp = up 16ths`, `down 8ths`,
`updown 16ths` (o `up and down`), `random 16ths`, `up triplets`,
`up beats`, `up 16ths 2 octaves`. Los pasos siguen el compás (en 6/8 una
corchea es un tercio de tiempo), y cada acorde vuelve a empezar desde su
nota más grave. Una línea llamada `arp` con notas (`arp = | do4 mi sol do5 |`)
sigue siendo una melodía.

```aratu
piano {
  chords = | Am | F | C | G |
  arp    = updown 16ths 2 octaves
}
```

## 8. Armonía por grados

**Acordes por grado.** En números romanos, relativos a la tonalidad del
principio de la pieza (do mayor si no hay `key:`): mayúscula es mayor,
minúscula es menor, y la cualidad va después. `bVII` toma prestado de fuera
de la tonalidad y `V7/V` es la dominante de la dominante. Con `:arp` el
acorde suena arpegiado, de la nota más grave a la más aguda; en una
melodía, `do4+mi4+sol4:arp`.

```aratu
key: C major
chords = | I | vi | ii7 | V7:arp |
```

| Escribe | Significa |
|---|---|
| `I` … `VII` | el grado, acorde mayor |
| `i` … `vii` | el grado, acorde menor |
| `V7`, `ii7`, `IV7M`, `vii°` | después del grado, el resto del cifrado |
| `bVII`, `#iv°` | un acorde de fuera de la tonalidad, un semitono abajo o arriba del grado |
| `V7/V`, `V7/ii` | la dominante del grado escrito después de la barra |
| `I:arp` | el acorde arpegiado |

**Melodías por grados.** En una línea de melodía, un número es un grado de
la tonalidad del comienzo de la pieza: `1` es la tónica en la octava 4, `8`
una octava arriba; una alteración después del número sale de la escala
(`3b`, `4#`), y cada coma baja una octava (`5,`, `1,,`). Los grados siguen la
escala mayor o la menor natural.

```aratu
key: A minor
melodia = | 1 3 5 7b | 8 _ 5, _ |
```

En una tonalidad menor los grados siguen la escala menor natural: en
`key: A minor` (o `tonalidad: La menor`), `i` es Am, `iv` es Dm, `VI` es F,
y la dominante con sensible se escribe `V7` (E7).

```aratu
key: A minor
chords = | i | iv | VI | V7 |
```

## 9. Matices y articulación

Las marcas de dinámica son las de la partitura: `ppp pp p mp mf f ff fff`, y
`sfz`, `fp`.

**Dentro de un compás**, la marca va en la nota con dos puntos, pegada o
con un espacio (`p:do4` o `p: do4`), y no cuenta como tiempo. Antes de corchetes, vale desde la primera nota
del grupo: `p:[do4< sol4]`. En `f:fa4`, la primera `f` es forte y lo demás
es la nota:

```aratu
melodia = | p:do4 mi4 sol4 do5 | f:sol4 _ _ _ |
```

**Los reguladores** se escriben como en la partitura: `<` crescendo, `>`
diminuendo, desde el tiempo siguiente hasta la próxima marca.

```aratu
melodia = | p:do4< re4 mi4 fa4 | f:sol4> fa4 mi4 re4 | p:do4 _ _ _ |
```

**Para una parte entera**, una línea cambia su nivel:

```text
piano: mf
piano: cresc to ff over 4 bars
drums: dim to p over 2 bars
all: fade out over 8 bars
```

Una línea de nivel lleva la parte entera hasta la dinámica que nombra:
`melodia: cresc to ff over 4 bars` sale de lo que está escrito y llega a ff
en el cuarto compás, aunque la línea esté escrita en p. Los acentos siguen
por encima de las otras notas, y `fade out` lleva la parte al silencio.

Cada marca vale una intensidad fija: ppp 16, pp 33, p 49, mp 64, mf 80, f
96, ff 112, fff 127. El acento suma a la marca en la que está la música. Un
regulador sin marca después avanza un escalón (de `mf` a `f`, por ejemplo)
hasta el final de la línea.

**Marcato y notas fantasma.** `s!` es marcato, más fuerte que la mayúscula.
`(s)` es una nota fantasma, casi sin sonido, como en la partitura de
batería; vale también para notas: `(do4)`.

**Ornamentos.** Van después de la nota, con dos puntos. `do5:tr` es un
trino: la nota y la de arriba en la tonalidad, cada octavo de tiempo,
empezando y terminando en la nota; `:tr#` y `:trb` suben o bajan la de
arriba. `do5:mord` es un mordente: la nota, la de arriba y la nota otra
vez, un octavo de tiempo cada una (menos en una nota corta); `do5:mordi`
usa la de abajo. También valen `:trill`, `:trinado`, `:trino`, `:mordent`
y `:mordente`. La vecina sigue la tonalidad de `key:` y sus cambios (do
mayor cuando no hay ninguna).

**Notas de adorno, flam y drag.** Un acento grave antes de una nota la
vuelve nota de adorno: no cuenta como tiempo y suena un instante antes de
la siguiente (`` `re5 do5 ``). Pueden ser varias (`` `si4 `do5 re5 ``),
pegadas o no, y de un compás al siguiente. En un tambor, el acento grave
pone un toque más suave del propio tambor justo antes: `` `s `` es un
flam, ``` ``s ``` un drag.

```aratu
key: G major
melodia = | sol4 si4 `do5 re5 _ | re5:mord do5 si4 la4 | la4:tr _ _ _ | sol4 _ _ _ |
sd = - `S - ``S
```

## 10. Tempo

```aratu
tempo: 96
at bar 3: rit to 70 over 2 bars
at bar 5: a tempo
hh = c c c c
```

| Escribe | Significa |
|---|---|
| `tempo: 96` | el primer tempo |
| `at bar 30: tempo 130` | un tempo nuevo en un compás |
| `rit to 80 over 2 bars` | ritardando (`rall` también vale) |
| `accel to 140 over 4 bars` | accelerando |
| `a tempo` | vuelve al tempo de antes del rit |
| `tempo primo` | vuelve al primer tempo |
| `tempo 120 -> 140 over 4 bars` | una rampa entre dos tempos |

**Cuándo ocurre un cambio.** Un cambio con `at bar N:` ocurre en ese compás.
Un cambio escrito solo ocurre donde empieza la pieza o, mientras tocas, en
el compás siguiente al momento en que lo escribes.

En un ritardando o accelerando el tempo cambia poco a poco, tiempo a tiempo,
como se lee en una partitura, y cada nota cae en su momento exacto.

**Calderón.** `^` en una nota la sostiene: `sol4^` dura el doble, y todas
las partes la esperan. Con un número, dura las veces que se escriban:
`sol4^3` dura el triple.

**Anacrusa.** `pickup: beat 4` hace que la pieza empiece en el tiempo 4 de
un primer compás incompleto. La anacrusa es el compás 0, y el compás 1 es el
primero completo, como cuentan los músicos. Una línea cuyo primer compás
mide lo mismo que la anacrusa empieza en ella; las demás empiezan en el
compás 1.

## 11. Expresión: rubato, swing y humanize

**Rubato** quiere decir tiempo robado, y el tiempo robado se devuelve.
`piano: rubato 10%` estira y encoge los tiempos dentro de cada compás y
llega a la barra a tiempo, de modo que el piano respira mientras la batería
mantiene el pulso. `all: rubato 10%` curva toda la pieza junta.

**Swing.** `swing 60%` retrasa cada segunda corchea (50% es recto, 66% es la
sensación de tresillo).

```aratu
swing 62%
hh = cc cc cc cc
bd = b - b -
```

**Humanize.** `humanize` agrega pequeñas desviaciones al azar de tiempo e
intensidad, como haría un músico; `humanize 5 ms` dice cuánto.

## 12. Repeticiones y saltos

Los signos de repetición y de salto de la partitura, y la repetición de un tiempo.

### Signos de repetición

```text
chords = |: Am | F |1 C | G :|2 C | C |      // repetición, primera y segunda casilla
chords = |: Am | F :| x4                      // el pasaje cuatro veces
chords = | Am | % | % | F |                   // % repite el compás anterior
chords = | Am | F | %% |                      // %% repite los dos anteriores
```

`|:` y `:|` marcan un pasaje que se toca dos veces, salvo que `x` diga
cuántas. `|1` y `|2` empiezan la primera y la segunda casilla.

### Saltos

Las señales van al principio del compás, los saltos al final:

```aratu
melodia = | do4 mi sol do5 | segno: re4 fa la _ | mi4 sol si _ | fine: do4 _ _ _ | sol4 _ _ _ D.S. al fine |
```

| Señal | Salto |
|---|---|
| `segno:` | `D.S.`, `D.S. al fine`, `D.S. al coda` |
| `fine:` | donde se detiene `al fine` |
| `coda:` | adonde va `to coda` |
| | `D.C.`, `D.C. al fine`: vuelve al principio |

La pieza se despliega como la lee un músico. Un salto sin su señal es un
error dicho con claridad: *"hay un D.S. en el compás 24 de `melodia`, pero
ningún segno para él"*.

### Repetir un tiempo

Una `x` pegada al corchete repite ese tiempo, cada vez en su propio tiempo:
`| [mi4 re do re]x4 |` es el grupo cuatro veces. La `x` va pegada al `]` (o
a un motivo); con espacio, `| - x8 |` sigue siendo ocho compases de
silencio. `4x` también vale: `[mi4 re do re]4x`. Las llaves son para el
azar (`{mi4|sol4}`); un grupo entre llaves sin `|` suena como grupo, con un
aviso para cambiarlas por corchetes.

## 13. Patrones, secciones y forma

El material se prepara de antemano y recibe un nombre:

```aratu
pattern groove {
  hh = cc cc co cc
  bd = b - b -
  sd = - s - s
}

pattern fill {
  hh = cc cc cc cc
  bd = bb -b bb -b
  sd = ss ss SS SS
}

play groove
at bar 4: play fill
at bar 5: play groove
```

### Forma

Las secciones son partes de la pieza con nombre, y una línea de forma las
ordena:

```aratu
section intro  { bajo = | la2 _ _ _ | mi2 _ _ _ | }
section verso  {
  bajo = | la2 _ mi2 _ | fa2 _ do3 _ |
  drums { hh = cc cc co cc; bd = b - b - }
}
section estribillo {
  guitarra { chords = | Am | F | C | G |; strum = D du -u du }
}
section final  { bajo = | la2 _ _ _ | }

form: intro verso x2 estribillo verso estribillo x2 final
```

Una sección guarda partes y líneas como la pieza entera, y dura lo que su
línea más larga. La forma toca las secciones en orden (`x2` toca una dos
veces) y luego vuelve a empezar; con `una vez` al final (`forma: intro
estrofa estribillo una vez`) suena una sola vez y la pieza termina, con sus
últimas notas sonando hasta el final. Un bloque puede ir en una sola línea, con
`;` entre las líneas.

### Variar un loop

```aratu
pattern groove { hh = cc cc co cc; bd = b - b -; sd = - s - s }
pattern fill   { hh = cc cc cc cc; sd = ss ss SS SS }
pattern crash  { cr = x - - - }

play groove x3, fill
every 8 bars, first: add crash
```

`play` elige el patrón que suena; `play groove x3, fill` toca una frase de
patrones en orden y la repite. `every 4 bars: play fill` toca el redoble en
el cuarto compás de cada cuatro, en lugar del groove; `add` toca un patrón
encima del que está sonando.

`cada 4 compases: toca fill` es un atajo para una condición sobre el
compás, `si compás mod 4 == 0: toca fill`, y `cada 4 compases, primero:`
para `si compás mod 4 == 1:` (con patrones de un compás): las dos formas
suenan igual. La lección *Decisiones* enseña el `si`.

Un `play` vale hasta el siguiente: `at bar 8: play fill` toca el redoble
del compás 8 en adelante. `once` (una vez) toca el patrón una vez y vuelve:

```text
at bar 8: play fill once     // el redoble en el compás 8, el groove de nuevo en el 9
now: play fill once          // un redoble ya, después el groove donde estaría
now: add crash once          // un platillo encima, una vez
```

El patrón que estaba sonando sigue contando sus compases mientras tanto, así
que `play groove x3, fill` no pierde su lugar en la frase. Con `every`, el
patrón ya suena una vez en cada vuelta, por eso `once` no va con `every`; y
también vale una frase entera: `every 8 bars: play fill x2, crash` toca los
dos redobles y el platillo en los tres últimos compases de cada ocho (con
patrones de un compás).
Dos patrones, o dos secciones, con el mismo nombre son un error.

## 14. Motivos, series, listas y transformaciones

Ideas cortas con nombre, usadas muchas veces: motivos, series dodecafónicas,
listas de melodías y las transformaciones que las cambian sin reescribirlas.

### Motivos

`motif nombre = …` da nombre a algunos tiempos, sin barras de compás, y el
nombre se usa en su lugar. El motivo puede definirse antes o después de
donde se usa, puede usar otros motivos, y mientras suena el editor enciende
las notas en la definición.

```aratu
key: C major
motif riff = [mi4 re do re]
melodia = | riff riff+1 riff.inv riff.retro |
```

| Escribe | El motivo |
|---|---|
| `riff+2`, `riff-1` | dos grados arriba, uno abajo, en la tonalidad (`key:`; do mayor si no hay) |
| `riff+3st` | tres semitonos arriba |
| `riff.inv` | invertido alrededor de la primera nota |
| `riff.retro` | las notas de atrás hacia adelante, en el mismo ritmo |
| `riff.ri` | retrógrado de la inversión; se combina con `+n`: `riff.ri+2` |
| `riffx4` | cuatro veces |

Una nota fuera de la escala, transpuesta por grados, guarda la distancia a
la nota de la escala que tiene debajo: do# un grado arriba es re#.

Un motivo, una serie o una lista no puede llamarse como una nota (`mi`,
`e`, `sol4`, `sib`): la nota dejaría de sonar donde aparece el nombre.

### Series dodecafónicas

`row nombre = …` guarda una serie: números de 0 a 11 (0 es do) o nombres de
nota, con o sin octava. La serie da las alturas y un ritmo con `o` da los
lugares, después de `from`:

```aratu
row serie = 0 11 3 4 8 7 9 5 6 1 2 10
melodia = | o o [o o] o | o _ [o o] o | O o o o | from serie.RI3 octave 4
```

Cada `o` toma la nota siguiente, y la serie vuelve a empezar cuando se
acaba, como en la isorritmia (`O` es una `o` acentuada). Las formas son
`P`, `I`, `R` y `RI`, cada una de 0 a 11 semitonos arriba: `serie.P0` es
la serie escrita, y `serie` sola también. `octave N` pone todas las notas
en la octava N. Después de `from` también vale un motivo (sus notas, en
orden) o un vector escrito ahí: `from [0 4 7]`. Una serie de doce notas que
repite alguna recibe un aviso, y la pestaña **Series**, junto a los mensajes
en Tocar, muestra la matriz 12×12 de cada serie, con los nombres de las
formas para hacer clic.

### Listas de melodías

`list nombre { }` guarda melodías, una por línea, con barras de compás;
pueden usar motivos y series.

```aratu
list temas {
  | mi4 re do re | mi mi mi _ |
  | re4 re re _ | mi sol sol _ |
}
melodia = temas.1
```

`temas.2` elige la segunda (se cuenta desde 1), `temas.all` las toca todas
en orden y `temas.random` sortea una entera en cada vuelta, siempre la misma
secuencia para la misma `seed`. Cambiar el número mientras suena cambia la
melodía en el compás siguiente. En el modo escenario, unos botones eligen la
melodía de cada lista, y Alt+1 a Alt+9 eligen la de la línea donde está el
cursor.

Cada compás de una línea también puede ser una melodía de la lista:
`bajo = | temas.1 | temas.3 | temas.2 |`, mezclada con compases escritos si
quieres, y `temas.all` en lugar de un compás pone todas, en orden. Una lista
que se nombra a sí misma se detiene, con un mensaje. `| temas.random |` es
lo mismo que `temas.random`: como sortea la línea entera, no la comparte
con otros compases.

### Transformaciones

Verbos cortos cambian una parte, una línea o un patrón sin reescribirlo:

| Verbo | Efecto |
|---|---|
| `hh.rotate 1` | desplaza el patrón una parte |
| `hh.density 50%` | conserva más o menos la mitad de los golpes |
| `drums.velocity 0.8` | toca más suave |
| `bajo.transpose +12` | una octava arriba |
| `melodia.invert` | invierte los intervalos |
| `melodia.retrograde` | la toca al revés |
| `melodia.ri` | retrógrado de la inversión |
| `melodia.augment` | duplica las figuras |
| `melodia.diminish` | divide las figuras a la mitad |
| `hh.fast 2` | dos compases de la línea en cada compás |
| `bajo.slow 2` | cada compás de la línea en dos |
| `lead.echo 1 eighth x3` | cada sonido otra vez una corchea después, tres veces, cada vez más suave |

Los nombres son los mismos de los motivos y las series: `.inv` o
`.invert`, `.retro` o `.retrograde`, `.ri`. `transpose` cuenta semitonos:
escribe la unidad, `+7 st`, porque `+7` solo cuenta grados en todo lo demás
(sin ella, Aratu avisa); `transpose +2 grados` sube dos grados de la escala. `fast` y `slow` llevan números
enteros y se multiplican: `augment` es `slow 2`, `diminish` es `fast 2`, y
`fast 2` con `slow 2` toca la línea como se escribió. `echo` lleva una
duración, como `over`. `rotate` y `transpose` llevan números enteros.
`density` cuenta por ciento, con o sin `%` (`density 50`); un número menor
que 1 necesita el `%` (`density 0.5%`), porque casi siempre se quiso decir
`50%`.

```aratu
melodia = | do4 re mi sol | la sol mi re |
melodia.transpose +7 st
```

## 15. Tocar en vivo

Mientras la pieza suena, la cambias; no la reescribes.

- **Todo se repite.** Cada línea suena sin parar, cada una con su largo.
- **Un cambio es una línea.** `hh = cc cc oc cc` cambia el hi-hat y nada
  más; las otras partes siguen.
- **Los cambios caen en el tiempo.** Una edición entra en el compás
  siguiente; `now:` la hace entrar en el tiempo siguiente: `now: play fill
  once` trae un redoble en el tiempo siguiente, y el groove vuelve en la
  barra donde estaría.
- **Prepara de antemano.** `at bar 17: play fill` programa un cambio;
  `at bar 17 beat 3:` lo hace entrar en el tercer tiempo (`beat 2.5` cae
  entre el 2 y el 3), y `from bar 17 to 24:` lo hace valer solo en esos
  compases: en el 25 vuelve lo que valía antes. Una línea también cambia en
  un compás: `at bar 9: melodia = | … |` toca la melodía nueva desde el 9,
  desde su principio. `play groove 3x` es lo mismo que `x3`.
- **Duraciones.** `over` acepta `bars`, `beats`, `eighths` y `sixteenths`
  en `cresc`, `fade`, `rit`, `accel`, rampas de tempo y parámetros:
  `piano: cresc to ff over 6 beats`.
- **Salir y volver.** `guitarra: out` silencia una parte desde el compás
  siguiente y `guitarra: in` la trae de vuelta; `all: out` detiene todo.
  Funcionan con `at bar` y `every` también.
- **Nada vuelve a empezar.** Las partes mantienen su lugar en el compás
  cuando otra cambia, y mientras el texto tenga un error, sigue sonando la
  última versión que estaba bien.

**El escenario.** Para tocar frente al público, el botón **Escenario** en
Tocar (o Ctrl+Shift+F) deja solo el código en la pantalla, en pantalla
completa y con letra grande para el proyector. El borde destella en el
primer tiempo de cada compás, los símbolos se encienden cuando suenan y el
primer mensaje aparece abajo. Una franja arriba muestra siempre el compás,
los tiempos y el tempo, con una línea que corre en la duración de un
compás. Los botones de la franja tocan y detienen, traen las escenas,
cambian el tamaño de la letra (A− y A+), muestran el mapa del ritmo abajo y
salen del escenario; desaparecen cuando el ratón se queda quieto y se
quedan en una pantalla táctil. Esc también sale. El botón **2 columnas**
divide el código en dos columnas, como en un periódico: la segunda empieza
donde termina la primera, y sigue así mientras escribes. Cada columna se
desplaza sola: mover una no mueve la otra, y cada una queda donde la
dejaste hasta que la letra cambie de tamaño. Editar en cualquiera cambia el
mismo texto. En el celular el escenario tiene una sola columna y su propio
tamaño de letra.
**Caber en pantalla** achica la letra a medida que la música crece, para que
todo quepa sin desplazar, hasta un tamaño todavía legible; a partir de ahí,
las columnas se desplazan. Apagado, la letra queda del tamaño elegido con A−
y A+, y se desplaza.

**Seguir la música y ver el sonido.** El botón **Seguir**, en Tocar y en
el escenario, lleva la pantalla al trozo que está sonando; espera
mientras escribes, haces clic o te desplazas. El visor muestra la onda de
la música mientras suena, y un clic en ella muestra las frecuencias. Una
línea con el nombre de una parte o de una línea, un punto y `onda`
(`bajo.onda`) dibuja debajo la onda de esa parte; con `rollo`
(`drums.hh.rollo`), las notas del compás pasando bajo una línea que
avanza, una fila para cada nota o tambor. La onda de una parte es su sonido
de verdad después de los efectos, leído del osciloscopio de Manguebyte
para esa parte y quieto en un paso por cero subiendo, unas tres vueltas de
la nota más grave; una línea de la batería, o una parte que toca el
provisional, se dibuja a partir de las notas que toca. Los dibujos no
cambian el sonido. El mapa del ritmo, debajo
del editor, muestra la música en el tiempo: una columna para cada compás,
en el orden en que suena, con la sección arriba, y una fila para cada
parte; una línea naranja lo recorre y él se desplaza con ella. Una pieza
que vuelve a empezar (una forma, un loop) aparece una vuelta sola.

**La cuenta.** El botón **Entrar**, arriba, abre tu cuenta de MusiMind o
crea una; qué es esa cuenta, qué pide y qué guarda está en el capítulo 22,
*Cuenta y ecosistema MusiMind*. Con la cuenta abierta, **Guardar en mi cuenta**
guarda allí la pieza del editor; desde entonces cada cambio se guarda
cerca de un segundo después de que se deja de escribir, como borrador, y
**Guardar versión** guarda una versión numerada que **Versiones** trae de
vuelta (lo que tenía el editor se guarda antes como versión). **Mis
piezas** las lista todas, para abrir, renombrar o borrar. Una pieza tiene
como mucho 64 KB, y su nombre y sus comentarios pasan por la moderación de
MusiMind. Abrir un ejemplo, un enlace compartido o una pieza del libro
deja la pieza de la cuenta como estaba. La sesión es un token de acceso de
pocos minutos (guardado en este navegador) y un token de renovación que la
API guarda en una cookie que la página no puede leer, que se cambia por un
token de acceso nuevo cuando se acaba; **Salir** la termina. **Entrar en Aratu con
Google** abre la misma cuenta por Google (capítulo 22). El botón **Entrar**
solo aparece donde la API de MusiMind responde junto al editor (en
`/api`).

**Tocar en una DAW.** El botón **DAW**, en Tocar, se conecta con el
plugin Aratu Bridge de Manguebyte en una pista de la DAW (puerto 47870,
salvo que el plugin tenga otro; `ws://127.0.0.1`). La página manda al
plugin lo que ella misma tocaría, las partes, sus efectos y números, los
archivos de las voces grabadas y cada nota, y el plugin los toca con el
mismo motor, en la pista; el navegador no hace ningún sonido. Los tiempos
de la página se vuelven tiempos de la línea de tiempo de la DAW, a su
tempo, y cada barra de compás se vuelve a poner en el tiempo de la DAW,
para que los dos relojes no se separen. Manda la DAW: su play empieza la
pieza en su compás siguiente, un salto del cursor la empieza otra vez ahí,
su stop la para, y su tempo se escribe en la línea `tempo:` de la pieza.
Mientras la DAW está en bucle, la pieza sigue a su tiempo y cada vuelta
suena. Con la DAW parada, la pieza suena desde la página y se oye en la
DAW. Los osciloscopios de las partes (`bajo.onda`) y los niveles no llegan
por la conexión; la onda se dibuja a partir de las notas. Si el plugin se
va, el sonido vuelve al navegador.

**Compartir y grabar.** El botón **Compartir**, en Tocar, copia un enlace
con la música adentro: quien abra el enlace oye y edita la misma pieza, y
Ctrl+Z le devuelve lo que tenía en el editor. La música va en la parte de la
dirección después del `#`, así que no pasa por ningún servidor. El botón
**Grabar** graba todo lo que sale por los altavoces, desde que se pulsa (y
empieza a tocar, si la música está parada) hasta que se pulsa de nuevo;
entonces el archivo se descarga, en WAV cuando el navegador puede.

**Gestos de escenario.** Una palabra cambia todo el arreglo, en el compás
siguiente, en el tiempo siguiente con `now:`, o en el compás marcado con
`at bar`:

| Escribe | Qué hace |
|---|---|
| `breakdown` (`quiebre`) | la batería, la percusión y el bajo salen |
| `build over 8 bars` (`subida en 8 compases`) | un redoble de caja en negras, corcheas, semicorcheas y fusas, creciendo, mientras un filtro pasa altos sube en todas las partes y vuelve al final; sin duración, 4 compases |
| `drop` (`caída`) | todo vuelve, con un platillo en el primer tiempo |
| `solo bajo`, `solo off` | solo suena una parte; `solo off` (o `all: in`) trae lo demás |

`from bar 17 to 24: breakdown` vale solo en esos compases.

**Ritmos listos.** `ritmo house` (o `groove`, `levada`) escribe las líneas
de una batería: house, techno, trap, dnb, breakbeat, hiphop, funk, rock,
reggaeton, funk carioca, bossa, samba, baião, maracatu. Los ritmos son en
4/4. Mientras suenan, la palabra se ilumina; una línea escrita con el mismo
nombre, en la misma parte, toma el lugar de la línea del ritmo.

**Atajos.** Ctrl+Enter toca o actualiza; Ctrl+. para; Ctrl+/ comenta las
líneas seleccionadas (dejan de sonar); Alt+M escribe o borra `parte: out`
para la parte de la línea del cursor; Alt+S escribe o borra `solo parte`.

**Escenas.** Ocho lugares, en Tocar y en el escenario, guardan la música del
editor y la traen de vuelta: clic en una escena vacía para guardar, en una
guardada (o Ctrl+Shift+1 a 8) para traerla, y Shift+clic para guardar
encima. Con la música sonando, la escena entra en el compás siguiente, y
Ctrl+Z lo deshace. Las escenas quedan en este navegador.

## 16. Azar

Un loop que se repite siempre igual pronto suena mecánico. El azar le da
vida: la computadora decide, un poco al azar, qué tocar en cada vuelta. Es
el *ad lib* de la partitura.

**A veces.** Un `?` después de un símbolo hace que suene solo a veces, la
mitad de las veces si no se dice otra cosa; un porcentaje dice con qué
frecuencia:

```aratu
hh = cc cc c?30% cc
sd = - s - s?80%
```

**Uno u otro.** Las llaves eligen una entre varias opciones, separadas por
`|`, en cada vuelta del loop:

```aratu
bajo = | {do2|sol1} _ do2 _ |
hh   = {cc|co} cc cc cc
```

**El mismo azar otra vez.** Las opciones se sortean de nuevo en cada vuelta,
pero a partir de una semilla fija, así que la misma pieza improvisa igual
cada vez que se toca desde el principio. `seed 7` elige otra improvisación;
`seed random` hace cada presentación distinta. Cambiar una línea no cambia
la improvisación de las otras, ni tampoco un comentario, un espacio o el
lugar del `seed`.

## 17. Sonidos y efectos

Cada parte tiene un sonido y una cadena de efectos, escrita como el camino
de la señal:

```aratu
bajo: synth.saw -> lowpass -> reverb
bajo = | do2 _ do2 mib2 | fa2 _ sol2 sib1 |
bajo {
  reverb.mix = 0.42
  lowpass.cutoff = 800 Hz
  lowpass.resonance = 0.3
}
```

Cada número que ajusta un parámetro también es un control: el editor dibuja
una perilla al lado, con la forma del parámetro (la de cutoff se mueve en
hercios en una escala logarítmica, la de mix de 0 a 1). Girar la perilla
reescribe el número, así que guardar el texto guarda la presentación.
Mantén Shift para pasos más finos. Un número escrito en otra unidad la
conserva: `1.2 kHz` gira en kilohercios, `40%` en porcentaje.

Los efectos son los de Manguebyte, y entran en la cadena en cualquier orden
(`bajo: synth.saw -> eq -> chorus -> delay`); el motor los ejecuta siempre
en el mismo orden, de los filtros al delay granular:

| Efecto | Parámetros |
|---|---|
| la parte | `volume` (0 a 1), `pan` (-1 izquierda a 1 derecha), `reverb.mix` (cuánto va a la reverb de la mezcla, 0 a 1) |
| `highpass`, `lowpass` | `cutoff` (20 a 20000 Hz), `resonance` (0 a 1) |
| `eq` | `low_gain`, `mid_gain`, `high_gain` (-24 a 24 dB), `low_freq`, `mid_freq`, `high_freq`, `mid_q` |
| `drive` | `amount` (0 a 36 dB), `output`, `mix`, `shape` (0 suave, 1 blando, 2 duro, 3 plegado, 4 válvula) |
| `bitcrush` | `bits` (1 a 16), `rate` (Hz), `mix` |
| `compressor` | `threshold`, `ratio`, `attack`, `release`, `knee`, `makeup`, `mix` |
| `chorus`, `flanger`, `phaser` | `mix`, `rate`, `depth`, y más: `voices`, `feedback`, `stages`… |
| `tremolo`, `autopan` | `rate`, `depth`, `shape` (0 senoide, 1 triángulo, 2 cuadrada, 3 y 4 sierra), `sync` (en tiempos) |
| `delay` | `time` (en s o ms), `feedback`, `mix`, `damping`, `pingpong`, `sync` (en tiempos) |
| `tube` (`valvula`) | `drive` (0 a 24 dB), `output`, `mix`: el drive de Manguebyte con su curva de válvula (forma 4), que aplana la parte de arriba de la onda antes que la de abajo y añade armónicos pares; en una cadena, o la válvula o el drive |
| `formant` (`formante`) | `vowel` (0 A, 1 E, 2 I, 3 O, 4 U, y los matices entre ellas), `shift` (-12 a 12 st), `gain` (dB), `mix` |
| `tape` (`cinta`) | `drive` (0 a 30 dB), `wow` y `flutter` (cents), `wow_rate`, `flutter_rate` (Hz), `asymmetry`, `drift`, `mix`; retrasa su parte unos 9 ms |
| `ringmod` | `frequency` (1 a 20000 Hz), `mix`, `spread` |
| `freqshift` | `shift` (-5000 a 5000 Hz), `feedback`, `mix` |
| `transient` (`transitorio`) | `attack_gain`, `sustain_gain` (-24 a 24 dB), `attack_time`, `sustain_time` (ms) |
| `multiband` (`multibanda`) | para `low_`, `mid_` y `high_`: `threshold`, `ratio`, `makeup`, `attack`, `release`; `knee`, y `low_freq`, `high_freq`, donde se encuentran las bandas |
| `widener` (`alargador`) | `width` (0 mono, 1 como está, 2 lo más ancho), `bass_mono` (1 deja los graves en el centro), `bass_freq` |
| `granular` | `position` (segundos atrás), `size` (ms), `density` (granos por segundo), `pitch` (st), `mix`, `feedback`, `spray`, `pitch_spray`, `spread` |

Al lado de `eq`, `tube`, `drive`, `lowpass` y `highpass` en una cadena, el
editor dibuja la curva del efecto con los números de la parte: la
respuesta del ecualizador y de los filtros, de los graves a los agudos, y
cuánto aplanan el sonido el drive y la válvula. La curva del `eq`, con un
clic, abre un ecualizador cuyos puntos de graves, medios y agudos se
arrastran; los números se reescriben en el código, o se escriben debajo
de la cadena cuando todavía no están.

**Los sonidos.** Cada sonido tiene un código, escrito al principio de la
cadena: `bajo: bass.slap -> reverb`, `drums: drums.808`, `piano:
piano.grand`. El panel **Sonidos**, junto a los mensajes en Tocar, los
muestra todos por familia (baterías, teclados, láminas y campanas, cuerdas
pulsadas, cuerdas frotadas, bajos, vientos, voces, sintetizadores), cada una una categoría que se abre con un clic y se divide en grupos (los pianos, los órganos, la percusión brasileña…), con más de doscientos setenta sonidos; la búsqueda abre las categorías donde encuentra algo y el panel guarda las que quedaron abiertas. Toca un compás de cada uno y pone
el código en el texto con un clic. Un código que no existe se avisa, con el
más parecido: *"¿quisiste decir `bass.slap`?"*. Sin código, la batería, la
guitarra y los acordes eligen solos.

Algunos sonidos tocan con el acento: en `bass.slap` la nota normal es el
pulgar y la mayúscula es el *pop*, la cuerda tirada (`| mi2 Mi3 mi2 Mi3 |`);
en `bass.acid` la mayúscula abre el filtro, como el accent de la TB-303.

Los sonidos marcados como **grabados** (pianos, clave, órgano de tubos,
arpa, marimba, vibráfono, xilófono, glockenspiel, kalimba, campanas
tubulares, saxo tenor, armónica, flauta dulce y la batería acústica) son
grabaciones de la Versilian Community Sample Library, de dominio público
(CC0), descargadas la primera vez que una pieza las usa. Mientras llegan,
suena en su lugar un sonido sintetizado parecido. Vienen a la frecuencia
con que se grabaron, en estéreo (la armónica, grabada en mono, en mono).
Los pianos, el órgano de tubos, el arpa, la marimba, el vibráfono, el
xilófono y el glockenspiel, las campanas tubulares, el saxo tenor, la
armónica y las piezas de la batería acústica (salvo el hi-hat abierto y el
aro) tienen grabaciones en dos o tres dinámicas: cuanto más suave la nota,
más suave y oscura la grabación que toca, y cuanto más fuerte, más
brillante (`f`, `ff` y un acento sobre `mf` llegan a la más fuerte; en la
batería, una nota fantasma `(s)` toca la más suave). En el órgano las dos
son registros, uno discreto y uno fuerte; en la armónica, las grabaciones
fuertes se tocan con acento. En el piano vertical y en la batería, las
notas grabadas más de una vez alternan sus tomas. Los demás sonidos se
sintetizan en el navegador.

La batería grabada de Alesson (`drums.alesson`) la grabó Alesson Queiroz y
también es de dominio público (CC0). Bombo, caja y crash son grabaciones,
con varias tomas de cada uno que se turnan; en la caja, la nota fantasma
`(s)` y las dinámicas más suaves tocan un golpe leve, y los acentos, uno
más fuerte. Las demás piezas (hi-hats, ride, toms) son sintetizadas.

**El motor de Manguebyte.** Todos los sonidos del panel suenan con el
motor de Manguebyte, el motor de audio del ecosistema, que funciona en el
navegador: los grabados en un sampler; guitarras y bajos (`guitar.nylon`,
`guitar.steel`, `bass.finger`, `bass.slap`) en cuerdas modeladas; el piano
eléctrico y la campana (`keys.epiano`, `keys.bell`) en FM; el órgano
(`keys.organ`) con su caja rotativa, cuya velocidad es `organ.rotary` (0
parada, 1 lenta, 2 rápida); el bajo 808 (`bass.808`), el acid
(`bass.acid`) y los sintetizadores (`synth.*`); las baterías electrónicas
(`drums.808`, `drums.909`, `drums.606`, `drums.cr78`, `drums.trap`,
`drums.house`, `drums.techno`, `drums.dnb`, `drums.lofi`, y
`drums.modeled`, cuyas piezas se modelan mientras suenan) en su caja de
ritmos; los códigos `poly.*`, los sonidos listos de su sintetizador
polifónico; la celesta y el steelpan (`mallets.celesta`,
`mallets.steelpan`) en láminas modeladas; las cuerdas frotadas
(`strings.*`, también en pizzicato), los vientos (`flute`, `clarinet`,
`sax`, `trumpet`, `trombone`) y las voces (`choir.aah`, `choir.ooh`,
`voice.solo`) como instrumentos modelados. Cada parte tiene sus
efectos en el motor, y la mezcla pasa por una reverb compartida, un
compresor de pegamento y un limitador. La percusión brasileña (pandeiro,
zabumba, triángulo, agogó, surdo, tamborim, alfaia, gonguê, ganzá, cuíca y
cajón), el golpe y la palmada suenan en la caja de ritmos de Manguebyte,
modelados, iguales en todos los kits: cuando el sonido de la parte no tiene
teclas para ellos (`drums.kit`, `drums.acoustic`, una guitarra en su
golpe), una caja de ritmos los toca a su lado, con los efectos y los números
de la parte. Un motor provisional toca una voz grabada cuya descarga
falló; si algo sale mal en una presentación, el interruptor del panel
Sonidos apaga Manguebyte y todo pasa al provisional.

**Un sonido solo suena después de descargado.** Al pulsar **Tocar** o **Escuchar**,
Aratu espera a que lleguen los sonidos de la pieza, y un aviso abajo de la
pantalla muestra cuáles se están descargando. Un sonido cambiado con la
música sonando entra cuando llega; hasta entonces sigue el anterior. Si una
descarga falla, o no responde en 60 segundos, el mismo aviso dice qué
sonido, por qué, y qué suena en su lugar: la copia del motor provisional o
un sonido parecido.

Los parámetros pueden cambiar por compás como todo lo demás: `at bar 16:
bajo.reverb.mix = 0.65`.

**Afinación.** `afinación:` (`tuning:`) afina la pieza entera; las notas
se escriben como siempre y solo cambia su altura. Lleva un temperamento,
`werckmeister iii`, `mesotónica`, `justa`, `pitagórica`, `kirnberger iii`,
`vallotti` o `young`, que parte de la tónica de `tonalidad:` (do cuando no
hay) o de la nota después de `en` (`afinación: justa en re`); pasos
iguales en la octava, `19-edo` o `24-edo`, donde cada tecla es un paso; y,
después de una coma o sola, la altura de una nota: `afinación:
werckmeister iii, la = 415 Hz`, `afinación: la = 432`. La batería no tiene
afinación. Manguebyte la toca desde su motor de revisión 1; el motor
provisional toca en doce pasos iguales con el la en 440 Hz.

```aratu
tempo: 72
tonalidad: re menor
afinación: mesotónica
órgano: keys.organ -> reverb
órgano = | d4+f4+a4 _ _ _ | a3+c#4+e4 _ _ _ |
```

## 18. Números que se mueven

**Parámetros que se mueven.** `bajo.lowpass.cutoff = 300 Hz -> 4000 Hz over
4 bars` lleva el cutoff de 300 a 4000 Hz en cuatro compases y lo deja ahí,
como un crescendo del sonido.

| Escribe | Qué hace |
|---|---|
| `A -> B over 4 bars` | de A a B, una vez, y se queda en B |
| `A <-> B over 4 bars` | va y vuelve, 4 compases para cada lado, sin parar |
| `A -> B over 4 bars, back over 2 beats` | sube y vuelve en otra duración, una vez |
| `A <-> B over 4 bars, back over 1 bar` | lo mismo, sin parar |
| `A -> B over 1 bar, loop` | sube y empieza otra vez desde A, en rampa |

> **Dos `vuelta`.** Después de un movimiento, `, vuelta en 2 tiempos` es el
> camino de vuelta, en español (`back over 2 beats`). Dentro de una cuenta,
> `vuelta` es el número de la vuelta de la línea (`sea meta = do4 + vuelta`;
> mira la lección *Valores y cuentas*). El lugar dice cuál es: la vuelta del
> movimiento solo viene después de `,` y la sigue `en`; la de la cuenta solo
> va dentro de una cuenta.

La duración va en `bars`, `beats`, `eighths` o `sixteenths`; en un compás
compuesto como 6/8, el tiempo es la negra con puntillo, tres corcheas. El
camino sigue la escala del parámetro: frecuencias y tiempos avanzan por
razones iguales, como gira la perilla, y mix, volumen y pan en línea recta.
Aratu marca un punto cada dieciseisavo de tiempo y el sonido se desliza entre
ellos.

Sin tiempo escrito, la línea empieza a moverse donde fue escrita: al
principio de la pieza, o en el compás siguiente si la música ya suena.
`at bar 9:` la hace empezar en el compás 9; `every 8 bars:` la hace
terminar al final de cada ocho compases, como un redoble, y
`every 8 bars, first:`, empezar en el primero. Un cambio posterior del mismo
parámetro (`at bar 17: bajo.lowpass.cutoff = 800 Hz`) toma su lugar.
Cambiar los números con la música sonando no hace que el movimiento empiece
de nuevo: sigue desde donde está, por el nuevo camino. Los dos números tienen
perilla, y mientras suena una segunda aguja muestra dónde está el parámetro;
una versión nueva del texto no lo hace volver al valor escrito.

## 19. Mezcla

Cada parte tiene `volume` (0 a 1) y `pan` (-1, toda a la izquierda, a 1,
toda a la derecha), como los faders y las perillas de panorama de una mesa de
mezcla: `drums.volume = 0.5`, `guitarra.pan = -0.6`. El `reverb.mix` de cada
parte dice cuánto de ella va a la sala compartida de la mezcla.

Una parte que solo existe dentro de secciones o patrones se mezcla igual,
desde afuera: el número vale donde sea que toque, y también en un cambio
`at bar` o en un número que se mueve.

```aratu
section baque { alfaia = O -o o_oo o; caja = Ssss Ssss Ssss Ssss }
form: baque x4
alfaia.volume = 1
at bar 3: alfaia.volume = 0.6
```

**Para toda la obra.** Un número escrito sin parte vale para todas:
`reverb.mix = 0.5` pone todas las partes en la reverb de la mezcla. Una
cadena escrita para `todos` (o `all`) pone sus efectos en todas las partes,
después de los de cada una. Y el propio bus de la mezcla, el master, tiene
sus números:

```aratu
todos: chorus -> delay
reverb.mix = 0.5
master.reverb.decay = 3 s
master.glue.on = 1
master.limiter.ceiling = -1
```

| Master | Qué es |
|---|---|
| `master.reverb.decay`, `.size`, `.damping`, `.level` | la reverb compartida: duración (s), tamaño, amortiguación, volumen (dB) |
| `master.glue.on`, `.threshold`, `.ratio`, `.makeup` | el compresor de pegamento: 1 lo enciende; umbral (dB), razón, ganancia (dB) |
| `master.gain` | el volumen antes del limitador, en dB |
| `master.limiter.ceiling` | el techo del limitador, de -12 a -0,3 dB |

**Ducking.** `pad: duck by kick` le hace sitio al bombo: con cada golpe
suyo el volumen del pad baja un 70% y vuelve en un tiempo, el latido que el
sidechain da en el estudio. `pad: duck by kick 50% over 1 eighth` dice
cuánto y en cuánto tiempo. Después de `by` va una parte (`drums`), una
línea (`bd`), o un tambor por su nombre (`kick`, `snare`, `clap`, `hat`, o
`bombo`, `caja`, `palmas`, `charles`) en cualquier línea que lo toque;
`all: duck by kick` baja todas las otras partes. Mueve el volumen de la
parte desde el valor escrito para ella, y sirve con `at bar`,
`from bar … to …` y `every`.

```aratu
drums { bd = b b b b }
pad = | la3+do4+mi4 _ _ _ |
pad: duck by kick 60% over 3 sixteenths
```

## 20. Referencia rápida

| Escribe | Significa |
|---|---|
| `meter: 4/4`, `tempo: 96`, `key: A minor` | el marco de la pieza |
| `afinación: werckmeister iii`, `afinación: 19-edo, la = 415 Hz` | la afinación: un temperamento, pasos iguales, la altura del la |
| espacio | siguiente tiempo |
| `cc`, `cccc`, `ccc` | corcheas, semicorcheas, tresillo en un tiempo |
| `_` | sostiene |
| `-` | silencio |
| `\| - \|`, `\| - x8 \|` | un compás de silencio, ocho compases de silencio |
| `c.c` | corchea con puntillo y semicorchea |
| mayúscula | acento |
| `do4'` | staccato |
| `c?`, `c?30%` | a veces (la mitad de las veces, o con qué frecuencia) |
| `{do2\|sol1}` | uno u otro, elegido en cada vuelta |
| `seed 7`, `seed random` | la misma improvisación otra vez, o una nueva cada vez |
| `\|` | barra de compás |
| `do4 mi sol` | notas, con la octava que sigue |
| `fa#4`, `mib4`, `c4` | alteraciones, letras |
| `[re mi]` | notas agrupadas en un tiempo (necesario para dos o más) |
| `do4+mi4+sol4` | notas juntas |
| `\| Am \| F \| C G \|` | acordes; compases divididos por igual |
| `d u m` | rasgueo hacia abajo, hacia arriba, apagado |
| `p:`, `mf:`, `f:` | dinámica en una nota |
| `<`, `>` | crescendo, diminuendo |
| `cresc to ff over 4 bars` | cambio de dinámica de una parte entera |
| `rit`, `accel`, `a tempo`, `tempo primo` | cambios de tempo |
| `tempo 120 -> 140 over 4 bars` | rampa de tempo |
| `sol4^` | calderón |
| `pickup: beat 4` | anacrusa |
| `rubato 10%`, `swing 60%`, `humanize` | expresión |
| `pattern nombre { }`, `play nombre`, `add nombre` | patrones con nombre, en orden o encima |
| `\|: :\|`, `:\| x4`, `\|1 \|2` | repetición, veces, casillas |
| `%`, `%%` | repite el compás anterior, los dos anteriores |
| `[mi4 re]x4`, `[mi4 re]4x` | un tiempo repetido cuatro veces |
| `motif riff = …`, `riff+2`, `riff+3st` | motivo con nombre; dos grados arriba; tres semitonos |
| `riff.inv`, `riff.retro`, `riff.ri` | inversión, retrógrado, retrógrado de la inversión |
| `row serie = 0 11 3 …`, `\| o o o o \| from serie.RI3` | serie dodecafónica; ritmo que recibe las notas de una forma |
| `list temas { }`, `temas.2`, `temas.all`, `temas.random` | lista de melodías; una por número, todas, al azar |
| `\| temas.1 \| temas.3 \|` | una melodía de la lista en cada compás |
| `segno:`, `coda:`, `fine:` | señales |
| `D.C.`, `D.S. al fine`, `D.S. al coda`, `to coda` | saltos |
| `section nombre { }`, `form: intro verso x2 estribillo` | secciones y forma |
| `every 4 bars: play fill` | variación dentro del loop |
| `play fill once`, `add crash once` | un patrón una vez, después vuelve |
| `at bar 30:` | cambio programado |
| `now:` | cambio en el tiempo siguiente |
| `at bar 30 beat 3:` | cambio en un tiempo del compás |
| `from bar 9 to 16:` | solo en esos compases; luego vuelve lo de antes |
| `at bar 9: melodia = …` | la línea cambia desde el compás 9 |
| `over 6 beats`, `over 8 eighths` | duraciones en tiempos, corcheas, semicorcheas |
| `guitarra: out`, `guitarra: in` | silencia una parte, la trae de vuelta |
| `->` | camino de la señal |
| `parte.parámetro = valor` | un parámetro, dibujado como perilla |
| `parte.lowpass.cutoff = 300 Hz -> 4000 Hz over 4 bars` | un parámetro que se mueve, una vez |
| `<->`, `back over 2 beats`, `loop` | va y vuelve; otra duración de vuelta; empieza de nuevo |
| `2[do re mi]` | tres notas en dos tiempos |
| `meter: 7/8 = 2+2+3` | compás aditivo |
| `s!`, `(s)`, `sol4^3` | marcato, nota fantasma, calderón tres veces más largo |
| `do5:tr`, `do5:mord`, `` `re5 do5 ``, `` `s `` | trino, mordente, nota de adorno, flam |
| una línea que empieza con `\|` | sigue la línea de música de arriba |
| `\| I \| vi \| V7/V \|`, `Am:arp` | acordes por grado; acorde arpegiado |
| `pandeiro = pd td pd td` | percusión brasileña |
| `breakdown`, `build over 8 bars`, `drop` | gestos de escenario: sale la base, sube, vuelve todo |
| `solo bajo`, `solo off` | solo suena una parte, y el fin del solo |
| `ritmo house` | una batería lista, que las líneas escritas cambian |
| `melodia = \| 1 3 5 8 \|`, `3b`, `5,` | melodía por los grados de la tonalidad; alteración; una octava abajo |
| `b(3,8)`, `b(3,8,2)` | ritmo euclidiano; girado dos pasos hacia después |
| `arp = up 16ths 2 octaves` | un arpegiador en los acordes de la parte |
| `hh.fast 2`, `bajo.slow 2`, `lead.echo 1 eighth x3` | más rápido, más lento, un eco |
| `pad: duck by kick 70% over 1 beat` | el pad le hace sitio al bombo |
| `reverb.mix = 0.5` (sin parte) | vale para todas las partes |
| `todos: chorus -> delay` | efectos en todas las partes |
| `master.reverb.decay = 3 s` | la mezcla: reverb, pegamento, limitador |
| `sea raíz = la2`, `raíz+2`, `raíz+2 st` | un valor; dos grados arriba; dos semitonos |
| `+`, `-`, `*`, `/`, `mod`, `( )` | cuentas: suma, resta, multiplicación, división, resto |
| `compás`, `vuelta`, `tiempo` en una cuenta | el compás, la vuelta de la línea, el tiempo donde cae la nota |
| `melodia.transpose +2 grados` | dos grados de la escala arriba (`+2 st`: semitonos) |
| `motivo subida(n) = [n n+1]`, `subida(do4)` | un motivo con parámetro, llamado con un valor |
| `patrón redoble(meta) { … }`, `toca redoble(sol4)` | un patrón con parámetro: cada llamada es un patrón |
| `riff+2.inv`, `riff+vuelta` | movimientos de izquierda a derecha; uno que sube en cada vuelta |
| `cada 2 tiempos: pad.lowpass.cutoff = 300 Hz -> 3000 Hz en 1 tiempo` | un parámetro que vuelve a empezar cada dos tiempos |
| `\| para i de 0 a 3: do4+i \|` | un bucle en el compás: escribe tiempos hasta el final del compás |
| `para cada nota en [do4 mi4 sol4]: nota` | un bucle por los elementos de una lista |
| `para i de 1 a 3: en el compás i * 4: toca redoble una vez`, `para … { }` | un bucle de declaraciones, en una línea o en un bloque |
| `si vuelta == 4: toca redoble sino: toca base` | una decisión en cada compás; `si … { } sino { }` en bloques |
| `==`, `!=`, `<`, `>`, `<=`, `>=`, `y`, `o`, `no` | comparaciones y la lógica de las condiciones |
| `par(vuelta)`, `impar(compás)`, `azar 50%`, `sección == estribillo` | vuelta par, compás impar, la mitad de las veces, la sección que suena |
| `\| do4 _ si impar(vuelta): mi4 sol4 sino: sol4 mi4 \|` | una decisión dentro del compás, hasta su final |
| `cada 4 compases:` | atajo para `si compás mod 4 == 0:` |

## 21. En español, portugués e inglés

Toda palabra clave de Aratu puede escribirse en inglés, portugués o
español, con o sin tilde, en mayúsculas o minúsculas. Las tres versiones
de la misma pieza suenan exactamente igual.

| Inglés | Portugués | Español |
|---|---|---|
| `meter:` | `compasso:`, `fórmula:` | `compás:` |
| `tempo:` | `andamento:`, `pulso:` | `pulso:` |
| `key:` | `tom:`, `tonalidade:` | `tonalidad:`, `tono:` |
| `tuning:` | `afinação:` | `afinación:` |
| `pickup: beat 4` | `anacruse: tempo 4` | `anacrusa: tiempo 4` |
| `seed` | `semente` | `semilla` |
| `form:` | `forma:` | `forma:` |
| `at bar 9:` | `no compasso 9:` | `en el compás 9:` |
| `at bar 9 beat 3:` | `no compasso 9 tempo 3:` | `en el compás 9, tiempo 3:` |
| `from bar 9 to 16:` | `do compasso 9 ao 16:` | `desde el compás 9 hasta el 16:` |
| `every 4 bars, first:` | `a cada 4 compassos, primeiro:` | `cada 4 compases, primero:` |
| `now:` | `agora:`, `já:` | `ahora:`, `ya:` |
| `play`, `add`, `once` | `toque`, `adicione`, `uma vez` | `toca`, `añade`, `una vez` |
| `pattern`, `section` | `padrão`, `seção` | `patrón`, `sección` |
| `motif`, `row`, `list` | `motivo`, `série`, `lista` | `motivo`, `serie`, `lista` |
| `temas.all`, `temas.random` | `temas.todas`, `temas.acaso` | `temas.todos`, `temas.azar` |
| `from serie octave 3` | `com serie oitava 3` | `desde serie octava 3` |
| `over 4 bars` | `em 4 compassos` | `en 4 compases` |
| `beats`, `eighths`, `sixteenths` | `tempos`, `colcheias`, `semicolcheias` | `tiempos`, `corcheas`, `semicorcheas` |
| `cresc to ff` | `cresc até ff` | `cresc hasta ff` |
| `back over 2 beats`, `loop` | `volta em 2 tempos`, `repete` | `vuelta en 2 tiempos`, `repite` |
| `all:`, `out`, `in` | `todos:`, `fora`, `dentro` | `todos:`, `fuera`, `dentro` |
| `breakdown`, `build`, `drop` | `quebra`, `subida`, `queda` | `quiebre`, `subida`, `caída` |
| `groove`, `solo off` | `levada`, `solo desliga` | `ritmo`, `solo apagado` |
| `chords`, `strum` | `acordes`, `batida` | `acordes`, `rasgueo` |
| `.transpose`, `.invert` | `.transpor`, `.inverter` | `.transponer`, `.invertir` |
| `.fast`, `.slow`, `.echo` | `.rapido`, `.lento`, `.eco` | `.rapido`, `.lento`, `.eco` |
| `arp = up and down`, `down`, `triplets`, `octaves` | `arpejo = sobe e desce`, `desce`, `tercinas`, `oitavas` | `arpegio = sube y baja`, `baja`, `tresillos`, `octavas` |
| `duck by kick` | `abaixa com o bumbo` | `agacha con el bombo` |
| `drums` | `bateria` | `batería` |
| `let` | `seja` | `sea` |
| `bar`, `loop`, `beat` (en una cuenta) | `compasso`, `volta`, `tempo` | `compás`, `vuelta`, `tiempo` |
| `degrees` | `graus` | `grados` |
| `for i in 1 to 4`, `for each x in [ ]` | `para i de 1 a 4`, `para cada x em [ ]` | `para i de 1 a 4`, `para cada x en [ ]` |
| `if`, `else`, `and`, `or`, `not` | `se`, `senão`, `e`, `ou`, `não` | `si`, `sino`, `y`, `o`, `no` |
| `even(x)`, `odd(x)`, `chance 50%`, `section` | `par(x)`, `ímpar(x)`, `acaso 50%`, `seção` | `par(x)`, `impar(x)`, `azar 50%`, `sección` |

Los nombres de los matices (`mf`, `cresc`), del tempo (`rit`, `a tempo`) y
de los signos (`D.S. al coda`) son italianos, como en la partitura, y
valen en los tres idiomas. Los sonidos y los efectos (`piano.grand`,
`lowpass.cutoff`) tienen un solo nombre.

## 22. Cuenta y ecosistema MusiMind

Aratu forma parte del ecosistema de **MusiMind** (musimind.com.br), una
plataforma de educación musical. Las dos casas usan **la misma cuenta**: la
cuenta que abres en aratu.live es una cuenta MusiMind, con el mismo correo y
la misma contraseña, y vale en los dos sitios. Por eso los **términos de uso**
y la **política de privacidad** que aceptas al crear la cuenta son los de
MusiMind, y cubren también a Aratu. Están escritos solo en portugués
(musimind.com.br/termos y musimind.com.br/privacidade).

**Entrar con Google.** Al tocar **Entrar en Aratu con Google**, el navegador
pasa por el servicio de acceso de MusiMind (api.musimind.com.br) y la
pantalla de Google menciona “musimind.com.br”. Es lo esperado:
Google muestra el nombre del servicio que confirma tu cuenta y, tras la
confirmación, vuelves a aratu.live, ya dentro. El primer acceso pide la fecha
de nacimiento y, a quien tiene menos de 18 años, el nombre y el correo de un
responsable, como MusiMind pide a todos.

**Qué se guarda y dónde.** En la cuenta MusiMind quedan tu nombre, tu correo
y las **piezas** que guardes (el código de cada una, el título y las
**versiones** numeradas). Quien no entra no guarda nada en la cuenta: lo que
escribes queda solo en este navegador. Las piezas de la cuenta aparecen
también en el Aratu dentro de MusiMind. Para borrar una pieza usa **Mis
piezas**; para eliminar la cuenta y los datos, usa la página de eliminación de
MusiMind (musimind.com.br/excluir-conta).
