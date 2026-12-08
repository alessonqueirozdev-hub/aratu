# Sons e efeitos

Até aqui cada parte tocava com o som que o Aratu escolhia. Agora você
escolhe: um piano, um violão de aço, um baixo slap, um sintetizador. E
passa o som por efeitos, como um guitarrista passa a guitarra pelos pedais.

## O som de uma parte

Escreva o nome da parte, dois-pontos e o código do som:

```aratu
tempo: 100
baixo: bass.slap
baixo = | mi2 Mi3 mi2 Mi3 | lá2 Lá3 lá2 Lá3 |
```

No `bass.slap`, a nota em maiúscula é o *pop*: a corda puxada, que
estala. Os códigos têm duas partes, a família e o instrumento:

| Família | Alguns sons |
|---|---|
| teclados | `piano.grand`, `piano.upright`, `piano.honky_tonk`, `keys.epiano`, `keys.rhodes`, `keys.organ`, `organ.gospel`, `keys.accordion`, `keys.harpsichord` |
| percussão de teclas e sinos | `mallets.marimba`, `mallets.vibraphone`, `mallets.celesta`, `mallets.steelpan`, `mallets.mbira`, `mallets.music_box`, `bells.tubular`, `bells.church` |
| cordas dedilhadas | `guitar.nylon`, `guitar.steel`, `guitar.flamenco`, `guitar.cavaquinho`, `guitar.banjo`, `world.oud`, `world.sitar`, `harp` |
| cordas de arco | `strings.violin`, `strings.viola`, `strings.cello`, `strings.bass`, `strings.section`, `strings.violin_pizz`, `strings.rabeca`, `strings.section_swell` |
| baixos | `bass.finger`, `bass.slap`, `bass.fretless`, `bass.808`, `bass.dub`, `bass.acid`, `bass.squelch`, `bass.synth`, `bass.fm` |
| sopros | `flute`, `flute.pan`, `flute.pife`, `clarinet`, `sax`, `sax.smooth`, `trumpet`, `trumpet.muted`, `trombone`, `sax.tenor`, `recorder.alto` |
| vozes | `choir.aah`, `choir.ooh`, `choir.whisper`, `voice.solo`, `voice.opera`, `voice.chop` |
| sintetizadores | `synth.saw`, `synth.pad`, `synth.supersaw`, `lead.theremin`, `lead.80s`, `pad.warm_slow`, `pluck.soft`, `brass.fat`, `fx.storm`, `poly.reese`, `poly.string_machine` |
| baterias | `drums.kit`, `drums.808`, `drums.909`, `drums.lofi`, `drums.jazz`, `drums.rock`, `drums.samba`, `drums.maracatu`, `drums.acoustic`, `drums.alesson` |

Abra o painel **Sons**, ao lado das mensagens em Tocar, para ouvir cada um
e pôr o código no texto com um clique. Todos tocam pelo motor do
**Manguebyte**, o motor de áudio do ecossistema do Aratu.

> Troque `bass.slap` por `bass.808` e depois por `guitar.steel`. As notas
> são as mesmas; o instrumento muda.

Os códigos `poly.` são os sons prontos do sintetizador polifônico do
Manguebyte: mais de sessenta, de pads e leads a baixos, plucks, stabs e
efeitos como `poly.riser`. As baterias eletrônicas imitam máquinas
famosas (`drums.808`, `drums.909`, `drums.606`, `drums.cr78`) e estilos
(`drums.trap`, `drums.house`, `drums.techno`, `drums.dnb`, `drums.lofi`);
as peças têm os mesmos nomes em todas, então trocar o kit não muda o
ritmo. Cordas de arco, sopros e coro são modelados enquanto tocam, sem
nada para baixar.

O painel **Sons** organiza tudo em **categorias** (as famílias da tabela) que se
abrem com um clique, e dentro delas em **grupos**: nos teclados, os pianos, os
elétricos, os órgãos e as palhetas; nas baterias, as eletrônicas, as acústicas e a
percussão brasileira. O Aratu guarda quais você deixou abertas. A busca olha
todas de uma vez e abre as que acham algo.

Além dos sons-base há variações prontas, feitas com o que o motor já sabe
fazer, sem nada para baixar: `piano.lofi`, `organ.gospel`, `keys.accordion`,
`guitar.viola_caipira`, `strings.rabeca`, `flute.pife`, `drums.samba`,
`drums.maracatu`, `lead.theremin`, `pad.warm_slow`, `bass.dub`. Algumas
levam efeitos próprios (o coro do acordeão, a fita do `drums.lofi_tape`); os
instrumentos do mundo (`world.oud`, `world.koto`, `world.sitar`) são
aproximações modeladas, não gravações.

```aratu
tempo: 96
sanfona: keys.accordion
baixo: bass.pick
sanfona = | [c4 e4 g4] _ _ _ | [f4 a4 c5] _ _ _ |
baixo = | c2 _ g2 _ | f2 _ c2 _ |
```

> Troque `drums: drums.808` por `drums.909` e depois por `drums.lofi`
> num ritmo seu. Depois ponha a melodia num `flute` e num `strings.violin`.

## A cadeia de efeitos

Depois do som, setas levam o sinal por efeitos, da esquerda para a direita,
como num pedalboard:

```aratu
tempo: 100
baixo: synth.saw -> lowpass -> reverb
baixo = | dó2 _ dó2 mib2 | fá2 _ sol2 sib1 |
```

| Efeito | O que faz |
|---|---|
| `lowpass` | abafa os agudos, como pôr a mão na frente da boca |
| `highpass` | tira os graves, como um rádio pequeno |
| `eq` | aumenta ou diminui graves, médios e agudos |
| `drive` | distorce, como um amplificador no talo |
| `valvula` (ou `tube`) | aquece e satura, como um amplificador de válvula |
| `bitcrush` | som de videogame antigo |
| `compressor` | iguala o volume, os fortes e os fracos |
| `chorus` | dobra o som, que fica largo e brilhante |
| `flanger`, `phaser` | o som "voando", como um avião passando |
| `tremolo` | o volume pulsando |
| `autopan` | o som indo de uma caixa de som para a outra |
| `delay` | eco |
| `reverb` | o som numa sala, numa igreja, num salão |
| `formant` (ou `formante`) | uma vogal no som, A E I O U, como a boca faz |
| `tape` (ou `fita`) | um gravador de fita: saturação quente e uma altura que balança |
| `ringmod` | metálico, como um sino, o som multiplicado por um tom |
| `freqshift` | cada parcial deslocado pelos mesmos hertz: desafinado de propósito |
| `transient` (ou `transiente`) | afia ou amacia o ataque de cada nota |
| `multiband` (ou `multibanda`) | um compressor para graves, médios e agudos separados |
| `widener` (ou `alargador`) | abre o som entre as caixas de som |
| `granular` | quebra o som em grãos pequenos e os espalha |

## Os números viram botões

Cada efeito tem os seus números, escritos como `parte.efeito.número`. E
cada número ganha um botão redondo, um knob, ao lado: arraste para cima ou
para baixo e o som muda na hora.

```aratu
tempo: 100
baixo: synth.saw -> lowpass -> delay
baixo = | dó2 _ dó2 mib2 | fá2 _ sol2 sib1 |
baixo.lowpass.cutoff = 800 Hz
baixo.lowpass.resonance = 0.3
baixo.delay.mix = 0.25
```

Os números de uma parte também podem ir num bloco com o nome dela, sem
repetir o nome:

```aratu
tempo: 100
baixo: synth.saw -> lowpass -> delay
baixo = | dó2 _ dó2 mib2 | fá2 _ sol2 sib1 |
baixo {
  lowpass.cutoff = 800 Hz
  delay.time = 375 ms
  delay.feedback = 0.4
}
```

Os números mais usados:

| Número | O que é |
|---|---|
| `lowpass.cutoff`, `highpass.cutoff` | onde o filtro corta, de 20 a 20000 Hz |
| `lowpass.resonance` | um pico no corte, de 0 a 1 |
| `drive.amount` | quanto distorce, de 0 a 36 dB |
| `chorus.mix`, `delay.mix` | quanto do efeito se ouve, de 0 a 1 |
| `delay.time` | o tempo do eco, em s ou ms |
| `delay.feedback` | quantas vezes o eco volta, de 0 a quase 1 |
| `tremolo.rate` | quantas vezes por segundo o volume pulsa |

O manual tem a lista completa. O knob do cutoff anda numa escala de
frequência como o ouvido percebe; segure Shift para passos mais finos.

## Equalizador e válvula

Ao lado de `eq`, `valvula`, `drive`, `lowpass` e `highpass` numa cadeia, o
editor desenha uma curva pequena que mostra o que o efeito faz, e ela
muda junto quando você gira os knobs. A do `eq` é a resposta do
equalizador: os graves à esquerda, os agudos à direita, para cima o que
aumenta. Clique nela e o equalizador abre grande: arraste os pontos dos
graves, dos médios e dos agudos, e os números são escritos no código. A
roda do mouse no ponto dos médios estreita ou alarga a faixa.

```aratu
tempo: 96
guitarra: guitar.steel -> eq -> valvula -> reverb
guitarra = | mi3 sol3 lá3 sol3 | mi3 _ ré3 _ |
guitarra.eq.low_gain = -6 dB
guitarra.eq.mid_gain = 4 dB
guitarra.eq.mid_freq = 900 Hz
guitarra.valvula.drive = 12 dB
```

A válvula é o drive do Manguebyte ajustado como uma válvula: uma curva
que arredonda o alto da onda antes do baixo, como uma válvula faz, o que
acrescenta os harmônicos pares que soam quentes, um pouco de ganho e o
volume trazido de volta. Os números dela são `valvula.drive` (de 0 a 24 dB), `valvula.output`
e `valvula.mix`. A curva ao lado dela mostra o quanto o som é achatado, e
brilha mais quanto mais forte ela é tocada. Como a válvula e o drive são o
mesmo estágio, uma cadeia usa um ou o outro.

## Afinação

Um piano é afinado em doze passos iguais, mas por séculos a música foi
tocada em outras afinações, e outras músicas dividem a oitava de outros
jeitos. A linha `afinação:` escolhe uma para a peça inteira:

```aratu
tempo: 72
tom: ré menor
afinação: mesotônica
órgão: keys.organ -> reverb
órgão = | d4+f4+a4 _ _ _ | a3+c#4+e4 _ _ _ |
```

| Escreva | O que é |
|---|---|
| `afinação: werckmeister iii` | um temperamento barroco: cada tom tem uma cor própria |
| `afinação: mesotônica` | a da Renascença: terças puras nos tons próximos |
| `afinação: justa` | intervalos puros a partir da tônica |
| `afinação: pitagórica`, `kirnberger iii`, `vallotti`, `young` | outros temperamentos históricos |
| `afinação: 19-edo`, `afinação: 24-edo` | a oitava em 19, ou 24, passos iguais; 24 dá quartos de tom |
| `afinação: lá = 415 Hz` | doze passos iguais com o lá em 415 Hz, a altura barroca |

Um temperamento parte da tônica do `tom:` da peça; `em ré` lhe dá outra
(`afinação: justa em ré`), e uma altura vem depois de uma vírgula:
`afinação: werckmeister iii, lá = 415 Hz`. Com passos iguais cada tecla é
um passo, então em `19-edo` de `c4` a `c#4` vai um dezenove avos de
oitava. As notas são escritas como sempre; só a altura delas muda. A
bateria não tem afinação.

> Toque um acorde no `keys.harpsichord` com `afinação: mesotônica` e
> depois com `afinação: 24-edo`, e escute as terças.

## Um número que muda num compasso

Como qualquer mudança, um número pode mudar num compasso:

```aratu
tempo: 100
baixo: synth.saw -> lowpass
baixo = | dó2 dó3 dó2 dó3 |
baixo.lowpass.cutoff = 400 Hz
at bar 3: baixo.lowpass.cutoff = 3000 Hz
```

## Exercícios

Estes exercícios conferem também o **som**: o instrumento, os efeitos e os
números.

Faça o baixo tocar com o baixo slap, `bass.slap`.

```aratu exercise sound=1
baixo: synth.saw
baixo = | mi2 Mi3 mi2 Mi3 |
```

```aratu answer
baixo: bass.slap
baixo = | mi2 Mi3 mi2 Mi3 |
```

Ponha um delay na cadeia do teclado, depois do chorus.

```aratu exercise sound=1
teclado: keys.epiano -> chorus
teclado = | dó4+mi4+sol4 _ _ _ |
```

```aratu answer
teclado: keys.epiano -> chorus -> delay
teclado = | dó4+mi4+sol4 _ _ _ |
```

Abafe o sintetizador: o cutoff do lowpass em 600 Hz.

```aratu exercise sound=1
baixo: synth.saw -> lowpass
baixo = | dó2 _ dó3 _ |
baixo.lowpass.cutoff = 5000 Hz
```

```aratu answer
baixo: synth.saw -> lowpass
baixo = | dó2 _ dó3 _ |
baixo.lowpass.cutoff = 600 Hz
```

Passe a guitarra por uma válvula, com 12 dB de drive.

```aratu exercise sound=1
guitarra: guitar.steel -> reverb
guitarra = | mi3 sol3 lá3 sol3 |
```

```aratu answer
guitarra: guitar.steel -> valvula -> reverb
guitarra = | mi3 sol3 lá3 sol3 |
guitarra.valvula.drive = 12 dB
```

Afine o cravo em Werckmeister III.

```aratu exercise sound=1
cravo: keys.harpsichord
cravo = | c4 e4 g4 c5 |
```

```aratu answer
afinação: werckmeister iii
cravo: keys.harpsichord
cravo = | c4 e4 g4 c5 |
```

Faça o sintetizador dizer O: um filtro de formantes na vogal 3.

```aratu exercise sound=1
voz: synth.saw -> reverb
voz = | a3 c4 e4 c4 |
```

```aratu answer
voz: synth.saw -> formante -> reverb
voz = | a3 c4 e4 c4 |
voz.formante.vowel = 3
```
