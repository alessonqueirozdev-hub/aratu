# Sonidos y efectos

Hasta aquí cada parte sonaba con el sonido que elegía Aratu. Ahora eliges
tú: un piano, una guitarra de acero, un bajo slap, un sintetizador. Y pasas
el sonido por efectos, como un guitarrista pasa la guitarra por los
pedales.

## El sonido de una parte

Escribe el nombre de la parte, dos puntos y el código del sonido:

```aratu
tempo: 100
bajo: bass.slap
bajo = | mi2 Mi3 mi2 Mi3 | la2 La3 la2 La3 |
```

En `bass.slap`, la nota en mayúscula es el *pop*: la cuerda tirada, que
chasquea. Los códigos tienen dos partes, la familia y el instrumento:

| Familia | Algunos sonidos |
|---|---|
| teclados | `piano.grand`, `piano.upright`, `piano.honky_tonk`, `keys.epiano`, `keys.rhodes`, `keys.organ`, `organ.gospel`, `keys.accordion`, `keys.harpsichord` |
| percusión de láminas y campanas | `mallets.marimba`, `mallets.vibraphone`, `mallets.celesta`, `mallets.steelpan`, `mallets.mbira`, `mallets.music_box`, `bells.tubular`, `bells.church` |
| cuerdas pulsadas | `guitar.nylon`, `guitar.steel`, `guitar.flamenco`, `guitar.cavaquinho`, `guitar.banjo`, `world.oud`, `world.sitar`, `harp` |
| cuerdas frotadas | `strings.violin`, `strings.viola`, `strings.cello`, `strings.bass`, `strings.section`, `strings.violin_pizz`, `strings.rabeca`, `strings.section_swell` |
| bajos | `bass.finger`, `bass.slap`, `bass.fretless`, `bass.808`, `bass.dub`, `bass.acid`, `bass.squelch`, `bass.synth`, `bass.fm` |
| vientos | `flute`, `flute.pan`, `flute.pife`, `clarinet`, `sax`, `sax.smooth`, `trumpet`, `trumpet.muted`, `trombone`, `sax.tenor`, `recorder.alto` |
| voces | `choir.aah`, `choir.ooh`, `choir.whisper`, `voice.solo`, `voice.opera`, `voice.chop` |
| sintetizadores | `synth.saw`, `synth.pad`, `synth.supersaw`, `lead.theremin`, `lead.80s`, `pad.warm_slow`, `pluck.soft`, `brass.fat`, `fx.storm`, `poly.reese`, `poly.string_machine` |
| baterías | `drums.kit`, `drums.808`, `drums.909`, `drums.lofi`, `drums.jazz`, `drums.rock`, `drums.samba`, `drums.maracatu`, `drums.acoustic`, `drums.alesson` |

Abre el panel **Sonidos**, junto a los mensajes en Tocar, para escuchar
cada uno y poner el código en el texto con un clic. Todos suenan con el
motor de **Manguebyte**, el motor de audio del ecosistema de Aratu.

> Cambia `bass.slap` por `bass.808` y después por `guitar.steel`. Las notas
> son las mismas; el instrumento cambia.

Los códigos `poly.` son los sonidos listos del sintetizador polifónico de
Manguebyte: más de sesenta, de pads y leads a bajos, plucks, stabs y
efectos como `poly.riser`. Las baterías electrónicas imitan máquinas
famosas (`drums.808`, `drums.909`, `drums.606`, `drums.cr78`) y estilos
(`drums.trap`, `drums.house`, `drums.techno`, `drums.dnb`, `drums.lofi`);
las piezas tienen los mismos nombres en todas, así que cambiar el kit no
cambia el ritmo. Las cuerdas frotadas, los vientos y el coro se modelan
mientras suenan, sin nada que descargar.

El panel **Sonidos** organiza todo en **categorías** (las familias de la tabla)
que se abren con un clic, y dentro de ellas en **grupos**: en los teclados, los
pianos, los eléctricos, los órganos y las lengüetas; en las baterías, las
electrónicas, las acústicas y la percusión brasileña. Aratu recuerda cuáles
dejaste abiertas. La búsqueda mira todas a la vez y abre las que encuentran algo.

Además de los sonidos base hay variaciones listas, hechas con lo que el motor ya
sabe hacer, sin nada que descargar: `piano.lofi`, `organ.gospel`,
`keys.accordion`, `guitar.viola_caipira`, `strings.rabeca`, `flute.pife`,
`drums.samba`, `drums.maracatu`, `lead.theremin`, `pad.warm_slow`, `bass.dub`.
Algunas llevan efectos propios (el coro del acordeón, la cinta de
`drums.lofi_tape`); los instrumentos del mundo (`world.oud`, `world.koto`,
`world.sitar`) son aproximaciones modeladas, no grabaciones.

```aratu
tempo: 96
acordeon: keys.accordion
bajo: bass.pick
acordeon = | [c4 e4 g4] _ _ _ | [f4 a4 c5] _ _ _ |
bajo = | c2 _ g2 _ | f2 _ c2 _ |
```

> Cambia `drums: drums.808` por `drums.909` y después por `drums.lofi` en
> un ritmo tuyo. Después pon la melodía en un `flute` y en un
> `strings.violin`.

## La cadena de efectos

Después del sonido, unas flechas llevan la señal por los efectos, de
izquierda a derecha, como en un pedalboard:

```aratu
tempo: 100
bajo: synth.saw -> lowpass -> reverb
bajo = | do2 _ do2 mib2 | fa2 _ sol2 sib1 |
```

| Efecto | Qué hace |
|---|---|
| `lowpass` | apaga los agudos, como poner la mano delante de la boca |
| `highpass` | quita los graves, como una radio pequeña |
| `eq` | sube o baja graves, medios y agudos |
| `drive` | distorsiona, como un amplificador al máximo |
| `valvula` (o `tube`) | calienta y satura, como un amplificador de válvulas |
| `bitcrush` | sonido de videojuego antiguo |
| `compressor` | iguala el volumen, los fuertes y los suaves |
| `chorus` | duplica el sonido, que queda ancho y brillante |
| `flanger`, `phaser` | el sonido "volando", como un avión que pasa |
| `tremolo` | el volumen latiendo |
| `autopan` | el sonido yendo de un parlante al otro |
| `delay` | eco |
| `reverb` | el sonido en una sala, una iglesia, un salón |
| `formant` (o `formante`) | una vocal en el sonido, A E I O U, como la forma la boca |
| `tape` (o `cinta`) | un grabador de cinta: saturación cálida y una altura que vacila |
| `ringmod` | metálico, como una campana, el sonido multiplicado por un tono |
| `freqshift` | cada parcial movido los mismos hercios: desafinado a propósito |
| `transient` (o `transitorio`) | afila o suaviza el ataque de cada nota |
| `multiband` (o `multibanda`) | un compresor para graves, medios y agudos por separado |
| `widener` (o `alargador`) | abre el sonido entre los parlantes |
| `granular` | rompe el sonido en granos pequeños y los esparce |

## Los números se vuelven perillas

Cada efecto tiene sus números, escritos como `parte.efecto.número`. Y cada
número tiene una perilla redonda al lado: arrástrala hacia arriba o hacia
abajo y el sonido cambia al instante.

```aratu
tempo: 100
bajo: synth.saw -> lowpass -> delay
bajo = | do2 _ do2 mib2 | fa2 _ sol2 sib1 |
bajo.lowpass.cutoff = 800 Hz
bajo.lowpass.resonance = 0.3
bajo.delay.mix = 0.25
```

Los números de una parte también pueden ir en un bloque con su nombre, sin
repetir el nombre:

```aratu
tempo: 100
bajo: synth.saw -> lowpass -> delay
bajo = | do2 _ do2 mib2 | fa2 _ sol2 sib1 |
bajo {
  lowpass.cutoff = 800 Hz
  delay.time = 375 ms
  delay.feedback = 0.4
}
```

Los números más usados:

| Número | Qué es |
|---|---|
| `lowpass.cutoff`, `highpass.cutoff` | dónde corta el filtro, de 20 a 20000 Hz |
| `lowpass.resonance` | un pico en el corte, de 0 a 1 |
| `drive.amount` | cuánto distorsiona, de 0 a 36 dB |
| `chorus.mix`, `delay.mix` | cuánto del efecto se escucha, de 0 a 1 |
| `delay.time` | el tiempo del eco, en s o ms |
| `delay.feedback` | cuántas veces vuelve el eco, de 0 a casi 1 |
| `tremolo.rate` | cuántas veces por segundo late el volumen |

El manual tiene la lista completa. La perilla del cutoff se mueve en una
escala de frecuencia como la percibe el oído; mantén Shift para pasos más
finos.

## Ecualizador y válvula

Al lado de `eq`, `valvula`, `drive`, `lowpass` y `highpass` en una cadena,
el editor dibuja una curva pequeña que muestra lo que hace el efecto, y
cambia cuando giras las perillas. La del `eq` es la respuesta del
ecualizador: los graves a la izquierda, los agudos a la derecha, hacia
arriba lo que sube. Haz clic en ella y el ecualizador se abre grande:
arrastra los puntos de los graves, los medios y los agudos, y los números
se escriben en el código. La rueda del ratón en el punto de los medios
estrecha o ensancha la banda.

```aratu
tempo: 96
guitarra: guitar.steel -> eq -> valvula -> reverb
guitarra = | mi3 sol3 la3 sol3 | mi3 _ re3 _ |
guitarra.eq.low_gain = -6 dB
guitarra.eq.mid_gain = 4 dB
guitarra.eq.mid_freq = 900 Hz
guitarra.valvula.drive = 12 dB
```

La válvula es el drive de Manguebyte ajustado como una válvula: una curva
que redondea la parte de arriba de la onda antes que la de abajo, como
hace una válvula, lo que añade los armónicos pares que suenan cálidos, un
poco de ganancia y el volumen devuelto a su lugar. Sus números son `valvula.drive` (de 0 a 24 dB),
`valvula.output` y `valvula.mix`. La curva a su lado muestra cuánto se
aplana el sonido, y brilla más cuanto más fuerte se la toca. Como la
válvula y el drive son la misma etapa, una cadena usa una u otro.

## Afinación

Un piano se afina en doce pasos iguales, pero durante siglos la música se
tocó en otras afinaciones, y otras músicas dividen la octava de otras
maneras. La línea `afinación:` elige una para la pieza entera:

```aratu
tempo: 72
tonalidad: re menor
afinación: mesotónica
órgano: keys.organ -> reverb
órgano = | d4+f4+a4 _ _ _ | a3+c#4+e4 _ _ _ |
```

| Escribe | Qué es |
|---|---|
| `afinación: werckmeister iii` | un temperamento barroco: cada tonalidad tiene su propio color |
| `afinación: mesotónica` | la del Renacimiento: terceras puras en las tonalidades cercanas |
| `afinación: justa` | intervalos puros desde la tónica |
| `afinación: pitagórica`, `kirnberger iii`, `vallotti`, `young` | otros temperamentos históricos |
| `afinación: 19-edo`, `afinación: 24-edo` | la octava en 19, o 24, pasos iguales; 24 da cuartos de tono |
| `afinación: la = 415 Hz` | doce pasos iguales con el la en 415 Hz, la altura barroca |

Un temperamento parte de la tónica de la `tonalidad:` de la pieza; `en re`
le da otra (`afinación: justa en re`), y una altura va después de una
coma: `afinación: werckmeister iii, la = 415 Hz`. Con pasos iguales cada
tecla es un paso, así que en `19-edo` de `c4` a `c#4` hay un diecinueveavo
de octava. Las notas se escriben como siempre; solo cambia su altura. La
batería no tiene afinación.

> Toca un acorde en el `keys.harpsichord` con `afinación: mesotónica` y
> luego con `afinación: 24-edo`, y escucha las terceras.

## Un número que cambia en un compás

Como cualquier cambio, un número puede cambiar en un compás:

```aratu
tempo: 100
bajo: synth.saw -> lowpass
bajo = | do2 do3 do2 do3 |
bajo.lowpass.cutoff = 400 Hz
at bar 3: bajo.lowpass.cutoff = 3000 Hz
```

## Ejercicios

Estos ejercicios comprueban también el **sonido**: el instrumento, los
efectos y los números.

Haz que el bajo suene con el bajo slap, `bass.slap`.

```aratu exercise sound=1
bajo: synth.saw
bajo = | mi2 Mi3 mi2 Mi3 |
```

```aratu answer
bajo: bass.slap
bajo = | mi2 Mi3 mi2 Mi3 |
```

Pon un delay en la cadena del teclado, después del chorus.

```aratu exercise sound=1
teclado: keys.epiano -> chorus
teclado = | do4+mi4+sol4 _ _ _ |
```

```aratu answer
teclado: keys.epiano -> chorus -> delay
teclado = | do4+mi4+sol4 _ _ _ |
```

Apaga el sintetizador: el cutoff del lowpass en 600 Hz.

```aratu exercise sound=1
bajo: synth.saw -> lowpass
bajo = | do2 _ do3 _ |
bajo.lowpass.cutoff = 5000 Hz
```

```aratu answer
bajo: synth.saw -> lowpass
bajo = | do2 _ do3 _ |
bajo.lowpass.cutoff = 600 Hz
```

Pasa la guitarra por una válvula, con 12 dB de drive.

```aratu exercise sound=1
guitarra: guitar.steel -> reverb
guitarra = | mi3 sol3 la3 sol3 |
```

```aratu answer
guitarra: guitar.steel -> valvula -> reverb
guitarra = | mi3 sol3 la3 sol3 |
guitarra.valvula.drive = 12 dB
```

Afina el clavecín en Werckmeister III.

```aratu exercise sound=1
clave: keys.harpsichord
clave = | c4 e4 g4 c5 |
```

```aratu answer
afinación: werckmeister iii
clave: keys.harpsichord
clave = | c4 e4 g4 c5 |
```

Haz que el sintetizador diga O: un filtro de formantes en la vocal 3.

```aratu exercise sound=1
voz: synth.saw -> reverb
voz = | a3 c4 e4 c4 |
```

```aratu answer
voz: synth.saw -> formante -> reverb
voz = | a3 c4 e4 c4 |
voz.formante.vowel = 3
```
