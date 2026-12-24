# Verificar el sorteo de Ronda

El [ejemplo público](https://eliseovt.github.io/ronda-demo/#ejemplo) usa tickets ficticios y un dato real de [drand Quicknet](https://api.drand.sh/v2/beacons/quicknet/rounds/35098694). La [lista y las reglas](https://github.com/eliseovt/ronda-demo/tree/aff43bd4be35c26508bcd3190812b1438237a5a0) quedaron publicadas antes de la ronda del 24 de diciembre de 2026 a las 08:04:06 UTC. Consulta la [ejecución de GitHub Pages](https://github.com/eliseovt/ronda-demo/actions/runs/51541232561) para contrastar los tiempos.

Descarga el repositorio, entra en esta carpeta y usa Rust estable con Cargo para comprobar el ejemplo.

```sh
cargo run --locked --release < ../acta.json
```

Puedes usar la misma orden con el acta descargada de tu prueba personal. El verificador toma el archivo por entrada estándar. Si la lista, la firma de la ronda, el azar, el ganador o los suplentes no concuerdan, termina con error. La web utiliza el mismo código compilado para WebAssembly.

El [método](../metodo.txt) describe el formato de la lista y el cálculo. El ejemplo público se compara con la huella publicada en el compromiso. Las pruebas locales no tienen fecha certificada. La verificación no acredita que las cuentas representen personas distintas ni que se haya entregado un premio real.

El ejemplo público conserva su lista original (versión 1). Una prueba local que incluya compras ficticias aprobadas o bonificaciones progresivas genera una lista de versión 2. El acta permite reproducir la selección sobre todos los tickets incluidos. Los datos de los pedidos se quedan fuera del acta. El verificador no comprueba la procedencia de cada ticket, pagos o invitaciones.

La firma se verifica con [drand-verify](https://github.com/noislabs/drand-verify), bajo licencia Apache 2.0. La clave pública corresponde a la [red Quicknet](https://api.drand.sh/v2/beacons/quicknet/info).
