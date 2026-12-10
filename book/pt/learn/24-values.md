# Valores e contas

Até aqui, cada nota e cada número foi escrito no lugar onde toca. Quando
a mesma nota aparece em muitos lugares, mudar a música quer dizer mudar
todos eles. Um **valor** dá nome a um número, a uma nota ou a uma duração,
e as **contas** fazem música com eles: subir dois graus, dividir pela
metade, contar as voltas.

## Um valor

`seja` dá um nome a um valor. Depois, o nome vale no lugar dele:

```aratu
tom: lá menor
andamento: 96
seja raiz = lá2
baixo = | raiz _ raiz+4 _ | raiz+5 _ raiz+4 _ |
```

O baixo toca `lá2 _ mi3 _ | fá3 _ mi3 _`. Troque `lá2` por `ré2` com a
música tocando: o baixo inteiro muda no próximo compasso, e nada
recomeça. Um número escrito num `seja` ganha um botão (knob) no editor;
girá-lo muda todos os lugares que usam o valor.

> Num valor, a nota precisa da oitava: `lá2`, não `lá`. E o nome não pode
> ser o de uma nota (`mi`), de uma palavra do Aratu (`tempo`) nem de uma
> parte ou linha da peça.

## Graus e semitons

Depois do nome de um valor, `+2` sobe **dois graus** da escala do tom,
como num motivo (`riff+2`), e `+2 st` sobe **dois semitons**:

```aratu
tom: dó maior
seja raiz = dó4
melodia = | raiz raiz+2 raiz+4 raiz+2st |
```

Toca dó, mi, sol (dois e quatro graus acima) e ré (dois semitons). Um
número sozinho dentro do compasso é um grau, como `| 1 3 5 |`; por isso
`seja grau = 5` e `| grau |` tocam o quinto grau.

## Contas com números

Um valor pode ser uma conta: `+` soma, `-` subtrai, `*` multiplica, `/`
divide, e os parênteses mudam a ordem. A conta é feita com frações
exatas: `1/3` é um terço.

```aratu
andamento: 110
seja forca = 0.8
baixo = | dó2 _ sol1 _ |
piano = | dó4+mi4+sol4 _ _ _ |
baixo.volume = forca - 0.1
piano.volume = forca / 2
```

O baixo fica em 0.7 e o piano em 0.4. Gire o botão do `0.8`: os dois
mudam juntos.

## Durações

Uma duração também é um valor, com a sua unidade: `compassos`, `tempos`,
`colcheias` ou `semicolcheias`.

```aratu
andamento: 90
seja passo = 1 colcheia
melodia = | mi4 sol lá _ | sol mi ré _ |
melodia.eco passo * 3 x2
```

Cada nota volta três colcheias depois, duas vezes. Some durações da mesma
unidade (`1 tempo + 2 tempos`); `1 tempo + 2` pede a unidade.

## Valores que mudam com a música

Três palavras leem a música enquanto ela toca:

| Palavra | O que vale |
|---|---|
| `compasso` | o número do compasso, a partir de 1 |
| `volta` | a volta da linha (ou do padrão, ou da seção), a partir de 1 |
| `tempo` | o tempo do compasso onde a nota cai, a partir de 1 |

> **Duas `volta`.** Numa conta, `volta` conta as voltas. Depois de um
> parâmetro que se move, `, volta em 2 tempos` quer dizer outra coisa: o
> caminho de volta do movimento (capítulo *Números que se movem* do
> manual). O Aratu sabe qual é pelo lugar onde a palavra está.

`mod` dá o resto da divisão, e faz um número andar em círculo: `compasso
mod 4` vai 1, 2, 3, 0, 1, 2…

```aratu
tom: dó maior
motif riff = [mi4 ré dó ré]
seja alvo = dó4 + volta mod 4
melodia = | riff riff riff alvo |
```

O último tempo sobe um grau a cada volta e, na quarta, volta ao dó.

```aratu
andamento: 124
baixo = | dó2 dó2 dó3 dó2 |
baixo.lowpass.cutoff = 200 Hz * (compasso mod 4 + 1)
```

O filtro do baixo abre em degraus, um a cada compasso: 400, 600, 800 e
200 Hz, e de novo.

> `a cada 4 compassos: toque virada` é uma conta com `compasso`: a virada
> toca quando `compasso mod 4` dá 0.

## Exercícios

Mude a raiz do baixo para `ré2`, mexendo num lugar só.

```aratu exercise
tom: lá menor
seja raiz = lá2
baixo = | raiz _ raiz+4 _ | raiz+5 _ raiz+4 _ |
```

```aratu answer
tom: lá menor
seja raiz = ré2
baixo = | raiz _ raiz+4 _ | raiz+5 _ raiz+4 _ |
```

Faça a melodia subir pela escala: a raiz, um grau acima, dois e três.

```aratu exercise
tom: dó maior
seja raiz = dó4
melodia = | raiz raiz raiz raiz |
```

```aratu answer
tom: dó maior
seja raiz = dó4
melodia = | raiz raiz+1 raiz+2 raiz+3 |
```

A segunda nota deve ficar um semitom acima da raiz, não um grau.

```aratu exercise
seja raiz = dó4
melodia = | raiz _ raiz+1 _ |
```

```aratu answer
seja raiz = dó4
melodia = | raiz _ raiz+1st _ |
```

Faça o eco vir três colcheias depois de cada nota, com uma conta e sem
mudar o valor.

```aratu exercise bars=2
andamento: 90
seja passo = 1 colcheia
melodia = | mi4 sol lá _ |
melodia.eco passo x2
```

```aratu answer
andamento: 90
seja passo = 1 colcheia
melodia = | mi4 sol lá _ |
melodia.eco passo * 3 x2
```

Faça a nota começar em dó4 na primeira volta, subir um grau a cada volta
e recomeçar depois de quatro voltas.

```aratu exercise bars=8
tom: dó maior
seja alvo = dó4
melodia = | alvo _ _ _ |
```

```aratu answer
tom: dó maior
seja alvo = dó4 + (volta - 1) mod 4
melodia = | alvo _ _ _ |
```

## Ver os valores enquanto toca

`mostrar` escreve um valor no console do editor (a aba *Console*) enquanto
a peça toca, sem mudar nenhum som. Serve para conferir uma conta:

```aratu
tom: dó maior
seja raiz = lá2
seja passo = 2 tempos
baixo = | raiz _ raiz+2 _ |
mostrar raiz + 2
mostrar passo * 2
```

O console mostra `raiz + 2 = dó3` e `passo * 2 = 4 tempos` uma vez só,
porque esses valores não mudam. Um valor que muda com a música aparece a
cada compasso:

```aratu
andamento: 124
baixo = | dó2 dó2 dó3 dó2 |
baixo.lowpass.cutoff = 200 Hz * (compasso mod 4 + 1)
mostrar 200 Hz * (compasso mod 4 + 1)
```

`mostrar` sozinho mostra o número do compasso, e a seção quando a peça
tem forma. Em espanhol é `muestra`; em inglês, `show`.
