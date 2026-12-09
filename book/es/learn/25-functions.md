# Funciones y bucles

Un motivo guarda una idea; con **parámetros**, guarda una idea que cambia
según lo que le pidas: la misma subida desde do, desde re o desde mi. Y un
**bucle** escribe muchas veces lo mismo, cambiando un número en cada
vuelta. Los dos ahorran escritura y muestran la idea detrás de la música.

## Motivos con parámetros

Entre paréntesis, después del nombre, van los parámetros. Dentro del
motivo, cada uno vale como un valor; quien llama da el valor:

```aratu
tono: do mayor
motivo subida(n) = [n n+1 n+2 n+1]
melodia = | subida(do4) subida(re4) subida(mi4) subida(do4) |
```

`subida(re4)` toca re, mi, fa, mi. Un motivo puede tener varios
parámetros, separados por coma, y el valor puede ser una cuenta:
`par(raíz+2, 4)`. Llamar con valores de menos o de más es un error que dice
cuántos lleva el motivo.

> Un motivo no puede usarse a sí mismo, ni a través de otros motivos: Aratu
> muestra el círculo (`ida → vuelta → ida`), y la pieza siempre termina de
> leerse.

## Patrones con parámetros

Un patrón también puede tener parámetros. Cada llamada es un patrón:

```aratu
tono: do mayor
patrón subida(meta) { m = | meta meta+1 meta+2 meta+3 | }
toca subida(do4), subida(sol4)
```

Los valores de un patrón son fijos: se arma una vez para ellos.

## El orden de los movimientos

Los movimientos de un motivo valen de izquierda a derecha, como una receta.
`riff+2.inv` sube dos grados y después invierte; `riff.inv+2` invierte y
después sube. El resultado es distinto:

```aratu
tono: do mayor
motivo riff = [mi4 re do]
melodia = | riff+2.inv riff.inv+2 - - |
```

Un movimiento que lee la música va al final: `riff+vuelta` sube un grado en
cada vuelta.

## Bucles en el compás

`para i de 0 a 3:` repite lo que viene después, dentro del compás, con `i`
valiendo 0, 1, 2 y 3:

```aratu
tono: do mayor
melodia = | para i de 0 a 3: do4+i |
```

Es lo mismo que `| do4 re4 mi4 fa4 |`. Con `para cada`, el bucle pasa por
los elementos de una lista:

```aratu
melodia = | para cada nota en [do4 mi4 sol4 do5]: nota |
```

El bucle va hasta el final del compás, y puede venir después de otros
tiempos: `| sol4 para i de 3 a 1: do4+i |`.

## Bucles de declaraciones

Al principio de una línea, el bucle repite una declaración (después de `:`)
o un bloque (entre `{ }`):

```aratu
patrón base { charles = cc cc cc cc; bombo = b - b - }
patrón redoble { caja = ss ss SS SS }
toca base
para i de 1 a 3: en el compás i * 4: toca redoble una vez
```

El redoble suena en los compases 4, 8 y 12. Los límites de un bucle son
fijos (números, cuentas, valores de `sea`), y todo bucle tiene un número
máximo de vueltas: la pieza nunca se traba.

## Cada N tiempos

Un parámetro que se mueve puede volver a empezar cada tantos tiempos:

```aratu
pulso: 120
pad = | la3+do4+mi4 _ _ _ |
cada 2 tiempos: pad.lowpass.cutoff = 300 Hz -> 3000 Hz en 1 tiempo
```

El filtro se abre en un tiempo, queda abierto en el otro, y vuelve a
empezar.

## Ejercicios

Haz que cada tiempo empiece un grado más arriba: do, re, mi y fa.

```aratu exercise
tono: do mayor
motivo subida(n) = [n n+1 n+2 n+1]
melodia = | subida(do4) subida(do4) subida(do4) subida(do4) |
```

```aratu answer
tono: do mayor
motivo subida(n) = [n n+1 n+2 n+1]
melodia = | subida(do4) subida(re4) subida(mi4) subida(fa4) |
```

Escribe la escala de do a fa con un bucle, en un solo compás.

```aratu exercise
tono: do mayor
melodia = | do4 do4 do4 do4 |
```

```aratu answer
tono: do mayor
melodia = | para i de 0 a 3: do4+i |
```

Toca el acorde de do, nota por nota, con `para cada`.

```aratu exercise
melodia = | do4 _ _ _ |
```

```aratu answer
melodia = | para cada nota en [do4 mi4 sol4 do5]: nota |
```

Haz que el redoble suene en los compases 4, 8 y 12 con un bucle.

```aratu exercise bars=12
patrón base { charles = cc cc cc cc; bombo = b - b - }
patrón redoble { caja = ss ss SS SS }
toca base
en el compás 4: toca redoble una vez
```

```aratu answer
patrón base { charles = cc cc cc cc; bombo = b - b - }
patrón redoble { caja = ss ss SS SS }
toca base
para i de 1 a 3: en el compás i * 4: toca redoble una vez
```

Sube el motivo dos grados antes de invertirlo, y no después.

```aratu exercise
tono: do mayor
motivo riff = [mi4 re do]
melodia = | riff.inv+2 _ _ _ |
```

```aratu answer
tono: do mayor
motivo riff = [mi4 re do]
melodia = | riff+2.inv _ _ _ |
```
