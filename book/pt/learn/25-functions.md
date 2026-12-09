# Funções e laços

Um motivo guarda uma ideia; com **parâmetros**, ele guarda uma ideia que
muda conforme o que você pede: a mesma subida a partir de dó, de ré ou de
mi. E um **laço** escreve muitas vezes a mesma coisa, mudando um número a
cada volta. Os dois economizam escrita e mostram a ideia por trás da
música.

## Motivos com parâmetros

Entre parênteses, depois do nome, vêm os parâmetros. Dentro do motivo,
cada um vale como um valor; quem chama dá o valor:

```aratu
tom: dó maior
motivo subida(n) = [n n+1 n+2 n+1]
melodia = | subida(dó4) subida(ré4) subida(mi4) subida(dó4) |
```

`subida(ré4)` toca ré, mi, fá, mi. Um motivo pode ter vários parâmetros,
separados por vírgula, e o valor pode ser uma conta: `par(raiz+2, 4)`.
Chamar com valores de menos ou de mais é um erro que diz quantos o motivo
leva.

> Um motivo não pode usar a si mesmo, nem por outros motivos: o Aratu
> mostra o círculo (`ida → volta → ida`), e a peça sempre termina de ser
> lida.

## Padrões com parâmetros

Um padrão também pode ter parâmetros. Cada chamada vira um padrão:

```aratu
tom: dó maior
padrão subida(alvo) { m = | alvo alvo+1 alvo+2 alvo+3 | }
toque subida(dó4), subida(sol4)
```

Os valores de um padrão são fixos: ele é montado uma vez para eles.

## A ordem dos movimentos

Os movimentos de um motivo valem da esquerda para a direita, como uma
receita. `riff+2.inv` sobe dois graus e depois inverte; `riff.inv+2`
inverte e depois sobe. O resultado é diferente:

```aratu
tom: dó maior
motivo riff = [mi4 ré dó]
melodia = | riff+2.inv riff.inv+2 - - |
```

Um movimento que lê a música vem por último: `riff+volta` sobe um grau a
cada volta.

## Laços no compasso

`para i de 0 a 3:` repete o que vem depois, dentro do compasso, com `i`
valendo 0, 1, 2 e 3:

```aratu
tom: dó maior
melodia = | para i de 0 a 3: dó4+i |
```

É o mesmo que `| dó4 ré4 mi4 fá4 |`. Com `para cada`, o laço passa pelos
itens de uma lista:

```aratu
melodia = | para cada nota em [dó4 mi4 sol4 dó5]: nota |
```

O laço vai até o fim do compasso, e pode vir depois de outros tempos:
`| sol4 para i de 3 a 1: dó4+i |`.

## Laços de declarações

No começo de uma linha, o laço repete uma declaração (depois de `:`) ou um
bloco (entre `{ }`):

```aratu
padrão base { chimbal = cc cc cc cc; bumbo = b - b - }
padrão virada { caixa = ss ss SS SS }
toque base
para i de 1 a 3: no compasso i * 4: toque virada uma vez
```

A virada toca nos compassos 4, 8 e 12. Os limites de um laço são fixos
(números, contas, valores de `seja`), e todo laço tem um número máximo de
voltas: a peça nunca trava.

## A cada N tempos

Um parâmetro que se move pode recomeçar a cada tantos tempos:

```aratu
andamento: 120
pad = | lá3+dó4+mi4 _ _ _ |
a cada 2 tempos: pad.lowpass.cutoff = 300 Hz -> 3000 Hz em 1 tempo
```

O filtro abre em um tempo, fica aberto no outro, e recomeça.

## Exercícios

Faça cada tempo começar um grau acima: dó, ré, mi e fá.

```aratu exercise
tom: dó maior
motivo subida(n) = [n n+1 n+2 n+1]
melodia = | subida(dó4) subida(dó4) subida(dó4) subida(dó4) |
```

```aratu answer
tom: dó maior
motivo subida(n) = [n n+1 n+2 n+1]
melodia = | subida(dó4) subida(ré4) subida(mi4) subida(fá4) |
```

Escreva a escala de dó até fá com um laço, num compasso só.

```aratu exercise
tom: dó maior
melodia = | dó4 dó4 dó4 dó4 |
```

```aratu answer
tom: dó maior
melodia = | para i de 0 a 3: dó4+i |
```

Toque o acorde de dó, nota por nota, com `para cada`.

```aratu exercise
melodia = | dó4 _ _ _ |
```

```aratu answer
melodia = | para cada nota em [dó4 mi4 sol4 dó5]: nota |
```

Faça a virada tocar nos compassos 4, 8 e 12 com um laço.

```aratu exercise bars=12
padrão base { chimbal = cc cc cc cc; bumbo = b - b - }
padrão virada { caixa = ss ss SS SS }
toque base
no compasso 4: toque virada uma vez
```

```aratu answer
padrão base { chimbal = cc cc cc cc; bumbo = b - b - }
padrão virada { caixa = ss ss SS SS }
toque base
para i de 1 a 3: no compasso i * 4: toque virada uma vez
```

Suba o motivo dois graus antes de inverter, e não depois.

```aratu exercise
tom: dó maior
motivo riff = [mi4 ré dó]
melodia = | riff.inv+2 _ _ _ |
```

```aratu answer
tom: dó maior
motivo riff = [mi4 ré dó]
melodia = | riff+2.inv _ _ _ |
```
