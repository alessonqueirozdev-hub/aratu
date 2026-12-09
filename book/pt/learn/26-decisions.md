# Decisões

Até aqui, a música se repete do mesmo jeito, ou muda num compasso marcado.
Com `se`, ela **decide**: a cada compasso, o Aratu olha uma condição e toca
uma coisa ou outra. A condição pode olhar o compasso, a volta, a seção que
toca, ou tirar a sorte.

## Se

`se`, uma condição e `:`; depois, o que acontece quando ela vale:

```aratu
padrão base { chimbal = cc cc cc cc; bumbo = b - b - }
padrão virada { caixa = ss ss SS SS }
toque base
se compasso mod 4 == 0: toque virada
```

`compasso mod 4 == 0` vale nos compassos 4, 8, 12…: a virada toca ali, e
a base nos outros. Para comparar, escreva `==`, com dois sinais; um `=` só
dá nome ou valor.

## Senão

Depois de `senão:` vem o que acontece quando a condição **não** vale:

```aratu
padrão base { chimbal = cc cc cc cc; bumbo = b - b - }
padrão prato { cr = x - - - }
padrão palmas { cp = - p - p }
toque base
se par(compasso): adicione prato senão: adicione palmas
```

`par(compasso)` vale nos compassos pares; `ímpar(volta)` nas voltas
ímpares. Para mais de uma linha, use blocos:

```aratu
padrão base { chimbal = cc cc cc cc; bumbo = b - b - }
padrão prato { cr = x - - - }
padrão palmas { cp = - p - p }
toque base
se par(compasso) {
  adicione prato
} senão {
  adicione palmas
}
```

## Comparar e juntar

| Escreva | Vale quando |
|---|---|
| `a == b`, `a != b` | são iguais, são diferentes |
| `a < b`, `a > b`, `a <= b`, `a >= b` | menor, maior, menor ou igual, maior ou igual |
| `c1 e c2`, `c1 ou c2`, `não c` | as duas valem, uma delas vale, a condição não vale |
| `par(x)`, `ímpar(x)` | o número é par, é ímpar |

Os parênteses agrupam: `se compasso > 4 e (par(compasso) ou compasso == 5):`.
Só se compara coisa do mesmo tipo: números com números, notas com notas.

## A seção e o acaso

`seção` é o nome da seção que está tocando, numa forma:

```aratu
padrão prato { cr = x - - - }
seção verso { baixo = | lá2 _ mi2 _ | }
seção refrão { baixo = | fá2 _ dó3 _ | }
forma: verso refrão
se seção == refrão: adicione prato
```

`acaso 30%` vale em três de cada dez compassos, sorteados pela `seed`: a
mesma peça decide igual toda vez que toca do começo.

```aratu
seed 3
padrão base { chimbal = cc cc cc cc; bumbo = b - b - }
padrão prato { cr = x - - - }
toque base
se acaso 30%: adicione prato
```

## Dentro do compasso

Um `se` também escolhe tempos, até o fim do compasso; os dois caminhos
ocupam os mesmos tempos:

```aratu
tom: dó maior
melodia = | dó4 _ se ímpar(volta): mi4 sol4 senão: sol4 mi4 |
```

Nas voltas ímpares, dó mi sol; nas pares, dó sol mi. Aqui `volta` conta as
voltas da linha, e `tempo` é o tempo do compasso onde cada nota cai.

## `a cada` é um atalho

`a cada 4 compassos: toque virada` é o mesmo que
`se compasso mod 4 == 0: toque virada`, e `a cada 4 compassos, primeiro:` é
`se compasso mod 4 == 1:` (com padrões de um compasso). O atalho é mais
curto; a regra mostra o que ele faz, e pode decidir de outros jeitos.

## Exercícios

Faça a virada tocar a cada 4 compassos, com `se`.

```aratu exercise bars=8
padrão base { chimbal = cc cc cc cc; bumbo = b - b - }
padrão virada { caixa = ss ss SS SS }
toque base
no compasso 4: toque virada uma vez
```

```aratu answer
padrão base { chimbal = cc cc cc cc; bumbo = b - b - }
padrão virada { caixa = ss ss SS SS }
toque base
se compasso mod 4 == 0: toque virada
```

Nos compassos ímpares, adicione as palmas.

```aratu exercise bars=4
padrão base { chimbal = cc cc cc cc; bumbo = b - b - }
padrão prato { cr = x - - - }
padrão palmas { cp = - p - p }
toque base
se par(compasso): adicione prato
```

```aratu answer
padrão base { chimbal = cc cc cc cc; bumbo = b - b - }
padrão prato { cr = x - - - }
padrão palmas { cp = - p - p }
toque base
se par(compasso): adicione prato senão: adicione palmas
```

O prato deve tocar só nos compassos depois do 4 que forem ímpares.

```aratu exercise bars=8
padrão base { chimbal = cc cc cc cc; bumbo = b - b - }
padrão prato { cr = x - - - }
toque base
se compasso > 4: adicione prato
```

```aratu answer
padrão base { chimbal = cc cc cc cc; bumbo = b - b - }
padrão prato { cr = x - - - }
toque base
se compasso > 4 e ímpar(compasso): adicione prato
```

Nas voltas pares, toque sol mi em vez de mi sol.

```aratu exercise bars=2
tom: dó maior
melodia = | dó4 _ mi4 sol4 |
```

```aratu answer
tom: dó maior
melodia = | dó4 _ se ímpar(volta): mi4 sol4 senão: sol4 mi4 |
```

O prato deve tocar só no refrão.

```aratu exercise bars=2
padrão prato { cr = x - - - }
seção verso { baixo = | lá2 _ mi2 _ | }
seção refrão { baixo = | fá2 _ dó3 _ | }
forma: verso refrão
adicione prato
```

```aratu answer
padrão prato { cr = x - - - }
seção verso { baixo = | lá2 _ mi2 _ | }
seção refrão { baixo = | fá2 _ dó3 _ | }
forma: verso refrão
se seção == refrão: adicione prato
```
