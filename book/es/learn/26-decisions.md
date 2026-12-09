# Decisiones

Hasta aquí, la música se repite igual, o cambia en un compás marcado. Con
`si`, **decide**: en cada compás, Aratu mira una condición y toca una cosa u
otra. La condición puede mirar el compás, la vuelta, la sección que suena,
o echar a la suerte.

## Si

`si`, una condición y `:`; después, lo que pasa cuando vale:

```aratu
patrón base { charles = cc cc cc cc; bombo = b - b - }
patrón redoble { caja = ss ss SS SS }
toca base
si compás mod 4 == 0: toca redoble
```

`compás mod 4 == 0` vale en los compases 4, 8, 12…: el redoble suena ahí, y
la base en los demás. Para comparar, escribe `==`, con dos signos; un solo
`=` da nombre o valor.

## Sino

Después de `sino:` va lo que pasa cuando la condición **no** vale:

```aratu
patrón base { charles = cc cc cc cc; bombo = b - b - }
patrón plato { cr = x - - - }
patrón palmas { cp = - p - p }
toca base
si par(compás): añade plato sino: añade palmas
```

`par(compás)` vale en los compases pares; `impar(vuelta)` en las vueltas
impares. Para más de una línea, usa bloques:

```aratu
patrón base { charles = cc cc cc cc; bombo = b - b - }
patrón plato { cr = x - - - }
patrón palmas { cp = - p - p }
toca base
si par(compás) {
  añade plato
} sino {
  añade palmas
}
```

## Comparar y juntar

| Escribe | Vale cuando |
|---|---|
| `a == b`, `a != b` | son iguales, son distintos |
| `a < b`, `a > b`, `a <= b`, `a >= b` | menor, mayor, menor o igual, mayor o igual |
| `c1 y c2`, `c1 o c2`, `no c` | valen las dos, vale una, la condición no vale |
| `par(x)`, `impar(x)` | el número es par, es impar |

Los paréntesis agrupan: `si compás > 4 y (par(compás) o compás == 5):`.
Solo se comparan cosas del mismo tipo: números con números, notas con notas.

## La sección y el azar

`sección` es el nombre de la sección que suena, en una forma:

```aratu
patrón plato { cr = x - - - }
sección verso { bajo = | la2 _ mi2 _ | }
sección estribillo { bajo = | fa2 _ do3 _ | }
forma: verso estribillo
si sección == estribillo: añade plato
```

`azar 30%` vale en tres de cada diez compases, sorteados con la `seed`: la
misma pieza decide igual cada vez que suena desde el principio.

```aratu
seed 3
patrón base { charles = cc cc cc cc; bombo = b - b - }
patrón plato { cr = x - - - }
toca base
si azar 30%: añade plato
```

## Dentro del compás

Un `si` también elige tiempos, hasta el final del compás; los dos caminos
ocupan los mismos tiempos:

```aratu
tono: do mayor
melodia = | do4 _ si impar(vuelta): mi4 sol4 sino: sol4 mi4 |
```

En las vueltas impares, do mi sol; en las pares, do sol mi. Aquí `vuelta`
cuenta las vueltas de la línea, y `tiempo` es el tiempo del compás donde cae
cada nota.

## `cada` es un atajo

`cada 4 compases: toca redoble` es lo mismo que
`si compás mod 4 == 0: toca redoble`, y `cada 4 compases, primero:` es
`si compás mod 4 == 1:` (con patrones de un compás). El atajo es más corto;
la regla muestra lo que hace, y puede decidir de otras maneras.

## Ejercicios

Haz que el redoble suene cada 4 compases, con `si`.

```aratu exercise bars=8
patrón base { charles = cc cc cc cc; bombo = b - b - }
patrón redoble { caja = ss ss SS SS }
toca base
en el compás 4: toca redoble una vez
```

```aratu answer
patrón base { charles = cc cc cc cc; bombo = b - b - }
patrón redoble { caja = ss ss SS SS }
toca base
si compás mod 4 == 0: toca redoble
```

En los compases impares, añade las palmas.

```aratu exercise bars=4
patrón base { charles = cc cc cc cc; bombo = b - b - }
patrón plato { cr = x - - - }
patrón palmas { cp = - p - p }
toca base
si par(compás): añade plato
```

```aratu answer
patrón base { charles = cc cc cc cc; bombo = b - b - }
patrón plato { cr = x - - - }
patrón palmas { cp = - p - p }
toca base
si par(compás): añade plato sino: añade palmas
```

El plato debe sonar solo en los compases después del 4 que sean impares.

```aratu exercise bars=8
patrón base { charles = cc cc cc cc; bombo = b - b - }
patrón plato { cr = x - - - }
toca base
si compás > 4: añade plato
```

```aratu answer
patrón base { charles = cc cc cc cc; bombo = b - b - }
patrón plato { cr = x - - - }
toca base
si compás > 4 y impar(compás): añade plato
```

En las vueltas pares, toca sol mi en lugar de mi sol.

```aratu exercise bars=2
tono: do mayor
melodia = | do4 _ mi4 sol4 |
```

```aratu answer
tono: do mayor
melodia = | do4 _ si impar(vuelta): mi4 sol4 sino: sol4 mi4 |
```

El plato debe sonar solo en el estribillo.

```aratu exercise bars=2
patrón plato { cr = x - - - }
sección verso { bajo = | la2 _ mi2 _ | }
sección estribillo { bajo = | fa2 _ do3 _ | }
forma: verso estribillo
añade plato
```

```aratu answer
patrón plato { cr = x - - - }
sección verso { bajo = | la2 _ mi2 _ | }
sección estribillo { bajo = | fa2 _ do3 _ | }
forma: verso estribillo
si sección == estribillo: añade plato
```
