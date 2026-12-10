# Valores y cuentas

Hasta aquí, cada nota y cada número se escribió en el lugar donde suena.
Cuando la misma nota aparece en muchos lugares, cambiar la música quiere
decir cambiarlos todos. Un **valor** le da nombre a un número, a una nota o
a una duración, y las **cuentas** hacen música con ellos: subir dos grados,
dividir por la mitad, contar las vueltas.

## Un valor

`sea` le da un nombre a un valor. Después, el nombre vale en su lugar:

```aratu
tono: la menor
pulso: 96
sea raíz = la2
bajo = | raíz _ raíz+4 _ | raíz+5 _ raíz+4 _ |
```

El bajo toca `la2 _ mi3 _ | fa3 _ mi3 _`. Cambia `la2` por `re2` con la
música sonando: el bajo entero cambia en el compás siguiente, y nada vuelve
a empezar. Un número escrito en un `sea` tiene un botón (knob) en el
editor; girarlo cambia todos los lugares que usan el valor.

> En un valor, la nota necesita su octava: `la2`, no `la`. Y el nombre no
> puede ser el de una nota (`mi`), el de una palabra de Aratu (`tempo`) ni
> el de una parte o una línea de la pieza.

## Grados y semitonos

Después del nombre de un valor, `+2` sube **dos grados** de la escala de la
tonalidad, como en un motivo (`riff+2`), y `+2 st` sube **dos semitonos**:

```aratu
tono: do mayor
sea raíz = do4
melodia = | raíz raíz+2 raíz+4 raíz+2st |
```

Toca do, mi, sol (dos y cuatro grados arriba) y re (dos semitonos). Un
número solo dentro del compás es un grado, como `| 1 3 5 |`; por eso
`sea grado = 5` y `| grado |` tocan el quinto grado.

## Cuentas con números

Un valor puede ser una cuenta: `+` suma, `-` resta, `*` multiplica, `/`
divide, y los paréntesis cambian el orden. La cuenta se hace con fracciones
exactas: `1/3` es un tercio.

```aratu
pulso: 110
sea fuerza = 0.8
bajo = | do2 _ sol1 _ |
piano = | do4+mi4+sol4 _ _ _ |
bajo.volume = fuerza - 0.1
piano.volume = fuerza / 2
```

El bajo queda en 0.7 y el piano en 0.4. Gira el botón del `0.8`: los dos
cambian juntos.

## Duraciones

Una duración también es un valor, con su unidad: `compases`, `tiempos`,
`corcheas` o `semicorcheas`.

```aratu
pulso: 90
sea paso = 1 corchea
melodia = | mi4 sol la _ | sol mi re _ |
melodia.eco paso * 3 x2
```

Cada nota vuelve tres corcheas después, dos veces. Suma duraciones de la
misma unidad (`1 tiempo + 2 tiempos`); `1 tiempo + 2` pide la unidad.

## Valores que cambian con la música

Tres palabras leen la música mientras suena:

| Palabra | Lo que vale |
|---|---|
| `compás` | el número del compás, desde 1 |
| `vuelta` | la vuelta de la línea (o del patrón, o de la sección), desde 1 |
| `tiempo` | el tiempo del compás donde cae la nota, desde 1 |

> **Dos `vuelta`.** En una cuenta, `vuelta` cuenta las vueltas. Después de
> un parámetro que se mueve, `, vuelta en 2 tiempos` quiere decir otra cosa:
> el camino de vuelta del movimiento (capítulo *Números que se mueven* del
> manual). Aratu sabe cuál es por el lugar donde está la palabra.

`mod` da el resto de la división, y hace que un número ande en círculo:
`compás mod 4` va 1, 2, 3, 0, 1, 2…

```aratu
tono: do mayor
motif riff = [mi4 re do re]
sea meta = do4 + vuelta mod 4
melodia = | riff riff riff meta |
```

El último tiempo sube un grado en cada vuelta y, en la cuarta, vuelve al do.

```aratu
pulso: 124
bajo = | do2 do2 do3 do2 |
bajo.lowpass.cutoff = 200 Hz * (compás mod 4 + 1)
```

El filtro del bajo se abre en escalones, uno en cada compás: 400, 600, 800
y 200 Hz, y otra vez.

> `cada 4 compases: toca redoble` es una cuenta con `compás`: el redoble
> suena cuando `compás mod 4` da 0.

## Ejercicios

Cambia la raíz del bajo a `re2`, tocando un solo lugar.

```aratu exercise
tono: la menor
sea raíz = la2
bajo = | raíz _ raíz+4 _ | raíz+5 _ raíz+4 _ |
```

```aratu answer
tono: la menor
sea raíz = re2
bajo = | raíz _ raíz+4 _ | raíz+5 _ raíz+4 _ |
```

Haz que la melodía suba por la escala: la raíz, un grado arriba, dos y tres.

```aratu exercise
tono: do mayor
sea raíz = do4
melodia = | raíz raíz raíz raíz |
```

```aratu answer
tono: do mayor
sea raíz = do4
melodia = | raíz raíz+1 raíz+2 raíz+3 |
```

La segunda nota debe quedar un semitono arriba de la raíz, no un grado.

```aratu exercise
sea raíz = do4
melodia = | raíz _ raíz+1 _ |
```

```aratu answer
sea raíz = do4
melodia = | raíz _ raíz+1st _ |
```

Haz que el eco llegue tres corcheas después de cada nota, con una cuenta y
sin cambiar el valor.

```aratu exercise bars=2
pulso: 90
sea paso = 1 corchea
melodia = | mi4 sol la _ |
melodia.eco paso x2
```

```aratu answer
pulso: 90
sea paso = 1 corchea
melodia = | mi4 sol la _ |
melodia.eco paso * 3 x2
```

Haz que la nota empiece en do4 en la primera vuelta, suba un grado en cada
vuelta y vuelva a empezar después de cuatro vueltas.

```aratu exercise bars=8
tono: do mayor
sea meta = do4
melodia = | meta _ _ _ |
```

```aratu answer
tono: do mayor
sea meta = do4 + (vuelta - 1) mod 4
melodia = | meta _ _ _ |
```

## Ver los valores mientras suena

`muestra` escribe un valor en la consola del editor (la pestaña
*Consola*) mientras la pieza suena, sin cambiar ningún sonido. Sirve para
comprobar una cuenta:

```aratu
tono: do mayor
sea raíz = la2
sea paso = 2 tiempos
bajo = | raíz _ raíz+2 _ |
muestra raíz + 2
muestra paso * 2
```

La consola muestra `raíz + 2 = do3` y `paso * 2 = 4 tiempos` una sola
vez, porque esos valores no cambian. Un valor que cambia con la música
aparece en cada compás:

```aratu
pulso: 124
bajo = | do2 do2 do3 do2 |
bajo.lowpass.cutoff = 200 Hz * (compás mod 4 + 1)
muestra 200 Hz * (compás mod 4 + 1)
```

`muestra` sola muestra el número del compás, y la sección cuando la pieza
tiene forma. En portugués es `mostrar`; en inglés, `show`.
