<!-- =============================================================================
HYDRA-UMC-HIL-BRIDGE - Hardware-in-the-loop bridge
Copyright (C) JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
GPL-3.0-or-later - see LICENSE
============================================================================= -->

<p align="center">
  <img src="images/HYDRA_UMC_BANNER.svg" alt="HYDRA-UMC-HIL-BRIDGE banner" width="100%">
</p>

# 🔁 HYDRA-UMC-HIL-BRIDGE

<p align="center"><a href="README.md">🇺🇸 English</a> | 🇪🇸 <b>Español</b> | <a href="README_fra.md">🇫🇷 Français</a> | <a href="README_ita.md">🇮🇹 Italiano</a> | <a href="README_deu.md">🇩🇪 Deutsch</a> | <a href="README_zho.md">🇨🇳 简体中文</a> | <a href="README_jpn.md">🇯🇵 日本語</a> | <a href="README_por.md">🇵🇹 Português</a></p>

### ⚡ Interfaz Hardware-in-the-Loop para Sincronización Real vs Virtual

<p align="center">
  <img src="https://img.shields.io/badge/License-GPL%203.0--or--later-blue.svg" alt="GPL 3.0 or later">
  <img src="https://img.shields.io/badge/Rust-2021-DEA584.svg" alt="Rust">
  <img src="https://img.shields.io/badge/Safety-Interlock-gated-red.svg" alt="Safety">
  <img src="https://img.shields.io/badge/Tests-299%20passing-2ea44f.svg" alt="Tests">
  <img src="https://img.shields.io/badge/Version-0.2.1-0f6cbd.svg" alt="Version">
  <img src="https://img.shields.io/badge/Maturity-functional-0F6CBD.svg" alt="Maturity">
</p>

---

> **Estado de seguridad física y de ciberseguridad:** este ecosistema no es un sistema de seguridad certificado. Todavía no existe una ruta de E-STOP por hardware, ni límites ni enclavamientos aplicados por el firmware; los comandos de movimiento solo han movido máquinas reales en una impresora 3D y en una máquina de pick and place (no en una CNC ni en un láser), y ninguna parada de aquí es una función de seguridad; las imágenes de firmware se comprueban con CRC-32 y una firma Ed25519, y una compilación de versión rechaza las claves de desarrollo publicadas (los cargadores de URTC detrás del relé ya no usan una clave compartida: la placa principal verifica un registro Ed25519 contra una tabla de claves públicas, y una placa de expansión instala una imagen solo cuando la placa principal le ha confirmado esa imagen exacta); TLS y TLS mutuo son opcionales y están desactivados por defecto; aún no se ha poblado ni probado ninguna placa propia. Lee la [línea base de seguridad](https://github.com/JuanenRac/HYDRA-UMC-DOCS/blob/main/docs/SECURITY_BASELINE.md) y el [modelo de amenazas](https://github.com/JuanenRac/HYDRA-UMC-DOCS/blob/main/docs/THREAT_MODEL.md) antes de fiarte de cualquier afirmación de aquí para la seguridad de una persona.

---

## 📋 De un vistazo

| | |
|---|---|
| Versión | `0.2.1` |
| Madurez | Funcional |
| Tests | 299 (`cargo test`) |
| Tecnología | Rust / hardware-in-the-loop I/O |
| Destino | La Raspberry Pi CM5 de una celda HYDRA-UMC |
| En hardware real | Solo simulado: probado con emuladores, dobles de prueba o simuladores; no consta ninguna ejecución en hardware real para esta versión |

**Ir a:** [Resumen](#-resumen) · [Arquitectura](#-arquitectura) · [Funciones](#-funciones) · [Seguridad y protección](#-seguridad-y-protección) · [Interfaces](#-interfaces) · [Configuración](#-configuración) · [Inicio rápido](#-inicio-rápido) · [Pruebas](#-pruebas) · [Resolución de problemas](#-resolución-de-problemas) · [Estructura del repositorio](#-estructura-del-repositorio) · [Proyectos relacionados](#-proyectos-relacionados)

## 🚦 Estado del proyecto

Cada línea es una parte de este repositorio y la luz dice hasta dónde llega hoy. Se escribe con lo que el repositorio puede demostrar (pruebas, compilaciones, ejecuciones), no con lo previsto.

🟢 Hecho y verificado · 🟡 Funciona, con límites conocidos · 🟠 Hecho a medias o sin verificar · 🔴 Sin hacer o sin funcionar

| Área | Estado | Qué significa aquí |
|---|---|---|
| Software | 🟡 | Funciona para su propósito principal; la comprobación de honestidad de este README lista lo que aún falta |
| Pruebas | 🟢 | 299 pruebas automáticas, ejecutadas en cada cambio |
| Hardware real | 🟠 | Solo simulado: probado con emuladores, dobles de prueba o simuladores; no consta ninguna ejecución en hardware real para esta versión |
| Integración | 🟠 | Sus mensajes y rutas se comprueban contra los contratos compartidos del SDK; no ha funcionado junto con el equipo real |
| Seguridad | 🟠 | Existen algunas protecciones (un token, límites a lo que acepta) pero no todas están cubiertas por pruebas; nadie ajeno al proyecto las ha revisado |
| Despliegue | 🟡 | Instalado como servicio en el banco de pruebas de la CM5 con su instalador y su unidad; se reinicia en cada actualización |
| Operación | 🟡 | Expone /metrics en el formato de texto de Prometheus con un resumen de salud; todavía no está conectado a un panel de supervisión |
| Actualizaciones | 🟡 | Se actualiza con HYDRA-UMC-UPDATER (trenes firmados, copias de seguridad y reversión probadas en un ordenador) |
| Parada y seguridad | 🔴 | La orden de parada existe, pero todavía nada la conecta con el equipo ni con su fuente de estado; la parada debe venir de otra parte del sistema |
| Documentación | 🟢 | README en ocho idiomas, comprobado contra el manifiesto en cada cambio |

## 🎯 Resumen

**HYDRA-UMC-HIL-BRIDGE** es la arteria de comunicación pensada para habilitar la funcionalidad Hardware-in-the-Loop (HIL). Enruta comandos entre los controladores físicos y el motor de Digital Twin y refleja el estado entre ambos; todavía no se le ha conectado ningún controlador real.

Permite a los desarrolladores enviar comandos desde cualquier interfaz (App, Suite, Studio) al simulador como si fuera un robot físico y, a la inversa, puede reflejar los movimientos de un robot físico en el mundo virtual para supervisión remota y seguimiento (shadowing) del gemelo digital.

## 🧩 Papel en HYDRA-UMC

**HYDRA-UMC-HIL-BRIDGE** está entre una interfaz de control y un robot que puede ser real o simulado. En modo real una orden mueve una articulación solo cuando el gemelo digital ha firmado un certificado de enclavamiento reciente para ella; en modo simulación el bridge refleja la posición. Decide; los transportes al controlador real y al gemelo están por llegar.

> **Plataforma:** donde este README dice CM5, se refiere al banco piloto que funciona hoy; la plataforma objetivo de HYDRA-UMC es una NVIDIA Jetson Orin NX de 16 GB, un diseño que no se ha construido ni probado.

## 🏛️ Arquitectura

La división por modo en `BRIDGE` y la compuerta del enclavamiento de
seguridad en la ruta `Modo Real` son reales hoy (`bridge.rs`/
`interlock.rs`), encaminando hacia un receptor en memoria en vez de un
proceso real en vivo. Todo lo que toca un proceso real `APP`, `TWIN` o
`CORE` mediante una conexión real sigue siendo trabajo futuro.

<p align="center">
  <img src="images/architecture.svg" alt="HYDRA-UMC-HIL-BRIDGE architecture" width="100%">
</p>

<details>
<summary>Versión en texto del diagrama (Mermaid)</summary>

```mermaid
flowchart LR
    APP["Interfaz de Control - planeado"] --> BRIDGE["HIL-BRIDGE - encaminamiento real v0"]
    BRIDGE -- Modo Simulación --> TWIN["HYDRA-UMC-TWIN - planeado"]
    BRIDGE -- "Modo Real (con enclavamiento - real v0)" --> CORE["Núcleo HYDRA-UMC (STM32) - planeado"]
    CORE -- Feedback --> BRIDGE
    TWIN -- Feedback --> BRIDGE
    BRIDGE --> APP
```

</details>

**Por qué está hecho así**

* **Por qué este puente no tiene carpetas `hardware/`/`firmware/`/`os/`.** Software puro - conecta hardware ya existente (apps reales, firmware real de HYDRA-UMC) con el gemelo digital, sin placa propia.
* **Por qué es hermano, no un submódulo, de HYDRA-UMC-TWIN.** Un puente hardware-in-the-loop necesita seguir funcionando (y seguir dejando fluir los comandos de un dispositivo real) con independencia de lo que esté haciendo en ese instante el propio bucle de renderizado/física de HYDRA-UMC-TWIN - un proceso separado significa que un reinicio del gemelo no descarta un comando real en curso.
* **Cómo encaja en el resto del ecosistema.** Permite que HYDRA-UMC-SUITE, HYDRA-UMC-ANDROID-CONTROL y HYDRA-UMC-IOS-CONTROL controlen HYDRA-UMC-TWIN como si fuera una célula real respaldada por HYDRA-UMC-SERVER - la misma superficie de control, un objetivo simulado.
* **Por qué el interbloqueo confía en el propio indicador `collision_imminent` del gemelo, y aun así añade una holgura mínima y falla en cerrado.** El gemelo ya ha hecho el razonamiento geométrico/físico real cuando informa del riesgo, así que el puente no vuelve a derivar colisiones; pero un gemelo que dice "sin colisión" a un milímetro, una distancia NaN o la ausencia de informe no son una afirmación de que el camino esté libre, así que bloquean el comando (`MIN_CLEARANCE_M` = 5 cm, un suelo conservador y no una distancia certificada: eso es del firmware). Mira la documentación del módulo `interlock.rs` para ver cómo refleja la frontera detectar-vs-imponer de HYDRA-UMC-SAFETY-ZONES.
* **Por qué el modo `Simulation` nunca está sujeto al enclavamiento.** Todo el sentido de encaminar un comando hacia el gemelo en vez de hardware real es poder ver una colisión predicha desarrollarse de forma segura - bloquearla ahí anularía la propia función que existe para respaldar.
* **Por qué `CommandSink` es un trait con solo una implementación en memoria `RecordingSink` hoy.** Todavía no existe ningún transporte gRPC/WebSocket real (ver el propio comentario de `Cargo.toml`) - `RecordingSink` es honesto al respecto: registra lo que se le pidió enviar sin transmitir a ningún sitio, el mismo razonamiento que `NullEStopRequester` en HYDRA-UMC-SAFETY-ZONES.
* **Por qué `CommandSink::send()` devuelve un `Result` en vez de `()`.** Un transporte real puede fallar en la entrega (timeout, desconexión) con independencia de si el enclavamiento permitió el comando - si `send()` no puede fallar, el puente no tiene forma de evitar afirmar éxito ante un comando que nunca llegó de verdad. `SimulatedTransport` existe justamente para que ese camino de fallo sea real y testeable hoy, sin esperar a que exista un transporte real.
* **Por qué `TransportFailure` es un `RouteOutcome` separado de `BlockedByInterlock`.** Son dos tipos distintos de "no ocurrió": uno es un rechazo deliberado de seguridad (el enclavamiento decidió no reenviarlo), el otro es una entrega de mejor esfuerzo que simplemente no se completó. Fusionarlos en un fallo genérico ocultaría qué capa de seguridad detuvo realmente el comando - útil para depurar y para cualquier política futura que los trate de forma distinta (reintentar un fallo de transporte es razonable; reintentar tras un bloqueo del enclavamiento no lo es).

## 🖼️ Capturas de pantalla

Capturadas en un banco de pruebas con datos de ejemplo inventados y sin ninguna instalación real detrás.

<p align="center">
  <img src="images/screenshots/route.png" alt="Encaminado de órdenes" width="100%">
</p>

<p align="center"><em>`route` envía una orden al gemelo en modo simulación y se niega a reenviarla al hardware real cuando el gemelo avisa de una colisión.</em></p>

## ✨ Funciones

* 🔑 **Token Bearer opcional:** en loopback la API no necesita token; fuera de loopback `serve` se niega a arrancar sin uno (`--token-file` o `HYDRA_UMC_HIL_BRIDGE_TOKEN`). Con un token configurado, toda petición debe enviar `Authorization: Bearer <token>` (comparación en tiempo constante); solo `GET /stats` (contadores) queda abierta; la ruta de salud del manifiesto es `GET /health`, que la unidad del servicio abre. *(implementado)*
* 🛡️ **Enclavamiento de Seguridad (v0):** el subcomando real `route` bloquea un comando destinado a hardware real siempre que un reporte de riesgo del gemelo indique una colisión inminente - ver "Comprobación de honestidad" abajo para lo que funciona hoy exactamente.
* 🧯 **El interbloqueo falla en cerrado (v0):** en modo `real` un comando solo se reenvía con un informe de riesgo del gemelo que diga que el camino está libre: sin informe se bloquea (omitirlo equivalía a "sin colisión", suficiente para llegar al hardware), una distancia NaN lo bloquea, y también menos de 5 cm de holgura aunque el gemelo no levantara `collision_imminent` (`MIN_CLEARANCE_M`). `--clear-distance METROS` da un informe de camino libre a la CLI; los cuerpos de petición de más de 16 KB se rechazan con `413`. Un informe que el llamante envía en la misma petición sigue siendo palabra del llamante hasta que exista el transporte del gemelo. *(implementado)*
* 🔏 **Los comandos reales los certifica el gemelo, y cada orden queda registrada:** en modo `real` el informe que decide un comando ya no es el que escribe quien llama. La petición lleva `certificate`, un informe de riesgo firmado con la clave Ed25519 de HYDRA-UMC-TWIN para exactamente esa articulación y posición; el bridge solo tiene la clave pública (`--twin-public-key-file`) y rechaza un certificado falsificado, de otro comando, de más de 2 s (`--certificate-max-age-ms`) o ya usado. Sin clave configurada el modo real bloquea todos los comandos; `--allow-unsigned-risk` (solo para el banco, anunciado en cada arranque) vuelve a creer el informe de quien llama. Cada orden real se registra (quien llama por `X-Hydra-Caller`, la dirección del par, si se presentó el token Bearer, el certificado y el resultado) antes de decidirse: con `--audit-log FICHERO` se añade a un fichero y, si el registro no puede escribirse, la orden se rechaza; `GET /audit` lista las últimas. Un vector de prueba fijo, comprobado con una implementación independiente de RFC 8032, se verifica en ambos repositorios. *(implementado, probado contra el binario real del gemelo; nunca contra hardware)*
* ✅ **Un veredicto «pass» del gemelo antes de mover el robot real (`require_twin_pass`, apagado por defecto):** con el interruptor encendido, una orden real solo se reenvía si su petición lleva el veredicto firmado del gemelo para su trayectoria (`POST /dryrun/trajectory`) y las muestras para las que se hizo. El puente recalcula el SHA-256 de las muestras, comprueba la firma Ed25519 con `--twin-public-key-file`, el robot (`--twin-robot-id`), la ventana de validez y que la orden sea un punto de la trayectoria que aún no se envió; `fail` e `incomplete` no permiten nada. `--require-twin-pass` lo enciende y lo bloquea; si no, un administrador de HYDRA-UMC-SERVER lo cambia con `POST /settings/twin-pass` (pide confirmación) y `--twin-pass-file` lo conserva. Véase [`docs/TWIN_PASS.md`](docs/TWIN_PASS.md).
* ⏱️ **Un comando real es un arrendamiento, y el puente para la articulación por sí solo cuando caduca:** el comando lleva `issued_at_ms`, `valid_for_ms` (como máximo 1000 ms, `--max-valid-for-ms`) y un `seq`; el que está caducado, viene del futuro, dura demasiado o no es más nuevo que el último de su articulación se bloquea antes de gastar su certificado. Si no llega un comando válido más nuevo antes de que termine el arrendamiento, el vigilante para la articulación, lo anota en la auditoría y lo cuenta en `GET /stats`, esté vivo o no el productor. Los comandos reales sin ventana se rechazan salvo con `--allow-undated-commands` (se anuncia en cada arranque). *(implementado contra el receptor que solo registra, aún sin transporte; nunca contra hardware)*
* 📐 **Las articulaciones y rangos del robot salen de su URDF, y las peticiones las atienden varios hilos:** `serve --urdf FICHERO` bloquea un comando real para una articulación que el URDF no tiene, una fija o una posición fuera de su `<limit>` antes de gastar su certificado (`outsideLimits` en `GET /stats`); con `serve --workers N` (8 por defecto) un cliente que envía media petición ocupa un hilo y no el puente, y las órdenes reales se siguen decidiendo de una en una. *(implementado; nunca contra hardware)*
* 🚧 **Predicción de colisión del gemelo, consultada en sombra (apagada por defecto):** con `serve --collision-shadow` (y `--twin-url`) el puente pregunta al gemelo, tras cada orden real entregada, si prevé un contacto con una zona o con el propio robot, y registra la respuesta en el registro de auditoría, en `GET /stats` y en la cabecera `X-Collision-Shadow`. Solo informa: nunca bloquea una orden ni cambia la decisión del enclavamiento, y un gemelo que no responde es `failed`, nunca `clear`. No probado con un robot real.
* 🌉 **Puente Bidireccional (v0, sin transporte todavía):** existe encaminamiento real basado en modo (Real/Simulación) y reflejo (mirroring) real e incondicional; todavía no hay ninguna conexión gRPC/WebSocket real hacia un HYDRA-UMC-TWIN o controlador HYDRA-UMC de verdad.
* ⚡ **Mirroring de Latencia Cero (parcial):** el subcomando real `mirror` refleja hoy un comando hacia un receptor en memoria; "latencia cero" sobre una conexión de red real sigue siendo trabajo futuro.
* 📡 **Protocolo Unificado (planeado):** usa gRPC para sincronización local de alta velocidad y WebSockets para monitorización remota - todavía no hay ningún transporte de red conectado, a propósito (ver `Cargo.toml`).
* 🧪 **Transporte a prueba de fallos, testeable sin hardware (v0):** `CommandSink::send()` devuelve un `Result` real, y un `SimulatedTransport` puede modelar un enlace con timeout o desconectado; el puente reporta un resultado `TransportFailure` diferenciado en vez de afirmar jamás que un comando fue entregado cuando no lo fue - se puede probar vía `--transport-latency-ms`/`--transport-timeout-ms`/`--transport-disconnected` en `route`.
* 🌐 **API HTTP en JSON (v0):** `serve [--addr ADDR] [--port PORT]` (por defecto `127.0.0.1:8113`) expone exactamente la misma lógica de encaminamiento/reflejo vía `POST /route`, `POST /mirror` y `GET /stats` sobre un servidor `tiny_http` real y bloqueante - el mismo binario que ejecuta la unidad `systemd/hydra-umc-hil-bridge.service` en una CM5 desplegada, solo en loopback. Ver [`docs/CLI_REFERENCE.md`](docs/CLI_REFERENCE.md) para el contrato completo de petición/respuesta.
* 🚧 **La sombra de colisión puede imponerse (apagada por defecto):** con `--collision-shadow-enforce` se pregunta al gemelo ANTES de encaminar una orden real, dentro del plazo de `--collision-shadow-timeout-ms`; un contacto previsto rechaza la orden (`409`), y también un gemelo que no responde a tiempo (`503`): una orden nunca sale sin comprobar. Las órdenes de simulación no se consultan. No probado con un robot real.
* 🩺 **Un `GET /health` uniforme, cerrado por defecto:** `serve --health-open` (o `HYDRA_UMC_HIL_BRIDGE_HEALTH_OPEN=1`) hace que el servicio responda a `GET /health` con `{"status": "ok", "service": ..., "version": ...}`, el mismo cuerpo en todos los servicios de la familia; sin el interruptor la ruta responde `404` como una ruta que no existe. Quien no esté en loopback debe presentar el token bearer del servicio, y el cuerpo no contiene rutas, configuración ni secretos.
* 🪪 **La identidad de HYDRA-UMC-SERVER, desactivada por defecto:** `serve --identity-key-file FICHERO` (o `HYDRA_UMC_HIL_BRIDGE_IDENTITY_KEY_FILE=FICHERO`) hace que el servicio acepte el token firmado que el servidor emite al iniciar sesión, junto a su propio token: un visor puede leer pero no cambiar, y una petición sin credencial se rechaza incluso en loopback. Sin el interruptor no cambia nada.
* 🛟 **Paradas que no dependen de nadie más:** el vigilante tiene su propio hilo, un cliente que nunca envía su cuerpo no ocupa ningún hilo de trabajo, una parada que no llega se repite, una orden sin respuesta queda vigilada, `SIGTERM` para las articulaciones antes de terminar el proceso y una opción desconocida impide el arranque. *(implementado; nunca contra hardware)*

**Comprobación de honestidad - qué funciona hoy de verdad:** `route --mode real|simulation --joint NOMBRE --position VALOR [--collision-risk] [--distance METROS] [--transport-latency-ms MS] [--transport-timeout-ms MS] [--transport-disconnected]` toma una decisión real de encaminamiento - el modo `simulation` siempre envía, el modo `real` está sujeto a un enclavamiento de seguridad real que bloquea el comando cuando no hay informe de riesgo del gemelo, cuando se indica `--collision-risk`, cuando la distancia es NaN o cuando hay menos de 5 cm de holgura (`--clear-distance METROS` aporta un informe despejado). `mirror --joint NOMBRE --position VALOR` refleja un comando incondicionalmente. `serve` expone ambos por HTTP JSON real en vez de invocaciones de CLI de un solo uso. Los tres encaminan por defecto hacia un receptor en memoria (`RecordingSink`, no un controlador real ni una instancia real de HYDRA-UMC-TWIN), o hacia un `SimulatedTransport` que puede fallar de verdad (timeout/desconexión) cuando se pasan los flags de transporte de arriba - todavía no hay transporte gRPC/WebSocket. Ver [`CHANGELOG.md`](CHANGELOG.md) para lo entregado exactamente, [`docs/CLI_REFERENCE.md`](docs/CLI_REFERENCE.md) para cada comando/endpoint, y la Hoja de Ruta abajo para lo que sigue por delante.

## 🔒 Seguridad y protección

| Amenaza | Defensa | Dónde |
|---|---|---|
| Mover una articulación contra una colisión | Una orden en modo real necesita un certificado de enclavamiento ed25519 firmado por el gemelo (dominio `hydra-umc-interlock-certificate-v1`), de 2000 ms como máximo (`--certificate-max-age-ms`), con un futuro de 1000 ms como máximo, nunca repetido (se recuerdan 8192 nonces) y con una holgura de al menos 0,05 m | `certificate.rs`, `interlock.rs` |
| Una orden sin certificado, sin fecha o con una validez enorme | Sin `--twin-public-key-file` (o `HYDRA_UMC_HIL_BRIDGE_TWIN_KEY_FILE`) en modo real se bloquean todas las órdenes; `--allow-unsigned-risk` es el ajuste de banco; las órdenes sin fecha necesitan `--allow-undated-commands` y la validez se limita con `--max-valid-for-ms` | `main.rs` |
| Una articulación desconocida o fuera de rango, y un enlace perdido | `--urdf` (o `HYDRA_UMC_HIL_BRIDGE_URDF`) define las articulaciones y sus rangos, y sin él no hay comprobación de rango; un vigilante (ciclo de 50 ms) para la articulación al vencer su concesión aunque los hilos de trabajo estén ocupados | `limits.rs`, `server.rs`, `watchdog.rs` |
| Acceso anónimo, cuerpos grandes, peticiones lentas | Un token Bearer de 16 caracteres como mínimo (`HYDRA_UMC_HIL_BRIDGE_TOKEN` o `--token-file`); un cuerpo mide como máximo 16 KiB (`413`), 8 trabajadores por defecto (`--workers`, de 1 a 256); cada decisión entra en un anillo de 200 entradas de auditoría (`--audit-log` guarda un fichero) | `access.rs`, `server.rs`, `audit.rs` |

**Lo que nunca hace:** nunca mueve una articulación en modo real sin un certificado firmado y reciente, y todavía no ha movido un robot real.

## 🔌 Interfaces

Una API HTTP en `127.0.0.1:8113` y una línea de órdenes, ambas con la misma lógica de decisión. El `Content-Type` es obligatorio (si no, `415`). La referencia completa es `docs/CLI_REFERENCE.md`.

| Topic o ruta | Qué lleva |
|---|---|
| `POST /route` | decidir una orden para una articulación (real o simulada) |
| `POST /mirror` | reflejar una posición entre el lado real y el virtual |
| `GET /stats`, `GET /audit` | contadores y el anillo de decisiones recientes |
| `serve` | `serve [--addr 127.0.0.1] [--port 8113] [--workers N] [--token-file FICHERO]`; la línea de órdenes de un solo uso admite `--joint --position --mode --collision-risk --distance --clear-distance` |

## ⚙️ Configuración

| Variable | Por defecto | Qué fija |
|---|---|---|
| `HYDRA_UMC_HIL_BRIDGE_TOKEN`, `--token-file` | sin token | el token Bearer, de 16 caracteres como mínimo |
| `HYDRA_UMC_HIL_BRIDGE_TWIN_KEY_FILE`, `--twin-public-key-file` | sin definir | la clave pública del gemelo; sin ella el modo real bloquea todas las órdenes |
| `HYDRA_UMC_HIL_BRIDGE_ALLOW_UNSIGNED_RISK` | `0` | `1` acepta órdenes sin certificado (solo en banco) |
| `HYDRA_UMC_HIL_BRIDGE_ALLOW_UNDATED_COMMANDS`, `--max-valid-for-ms` | desactivado | aceptar órdenes sin fecha; tope de cuánto vale una orden |
| `HYDRA_UMC_HIL_BRIDGE_URDF`, `--urdf` | sin definir | el URDF cuyas articulaciones y rangos se comprueban |
| `HYDRA_UMC_HIL_BRIDGE_AUDIT_LOG`, `--audit-log` | solo el anillo | guardar también las entradas de auditoría en este fichero |
| `--certificate-max-age-ms`, `--workers` | `2000`, `8` | edad máxima de un certificado; hilos de trabajo (1 a 256) |

Tres interruptores más, todos desactivados por defecto. `--safety-zones-url` (con `--safety-zones-token-file`, `--safety-zones-timeout-ms` y `--safety-zones-max-age-ms`, 5000 por defecto) convierte el estado de HYDRA-UMC-SAFETY-ZONES en una condición más del enclavamiento: una orden real sigue adelante solo mientras el monitor de zonas dice `READY` y lo dijo hace poco; cualquier otro estado, el silencio o un estado antiguo la rechaza (`409`, `503`). `--record-url` (con `--record-session` y `--record-token-file`) envía cada orden decidida y cada posición medida a HYDRA-UMC-DATALAKE como una sesión, sin esperarlo nunca; `--replay` añade `POST /replay`, que lee una sesión y la ejecuta de nuevo solo en modo simulación, comparándola con los límites del URDF actual. `GET /metrics` también da el motivo de cada rechazo (`hydra_umc_hil_bridge_refused_total`) y el tiempo de respuesta de `/route`, por modo, como histograma.

## 🚀 Inicio rápido

Requiere una cadena de herramientas estable reciente de Rust (`cargo`); Python 3 solo hace falta para las herramientas del proyecto.

```bash
cargo test                                                    # 299 tests, no hardware
bash run.sh        # Linux, macOS (run.bat on Windows)
cargo run --release -- serve --port 8113 --token-file token.txt   # real mode also needs --twin-public-key-file
```

## 🧪 Pruebas

299 pruebas de Rust se ejecutan con `cargo test`; están dentro de los módulos de `src/`. No necesitan hardware ni red.

El CI ejecuta `HYDRA_UMC_CI=1 python tools/ci_validate.py`, que comprueba el manifiesto, los documentos, los ocho README y las imágenes.

## 🏗️ Compilación y publicación

Requiere el toolchain de Rust (`cargo`/`rustc`, instalar vía [rustup](https://rustup.rs)) y Python 3.10+ (para `bump_version.py` y `tools/ci_validate.py`).

```bash
# Linux / macOS
./build.sh   # `cargo test` (299 tests), luego `cargo build --release`
./run.sh     # ejecuta target/release/hydra-umc-hil-bridge, imprime nombre + version + rol
```

```bat
:: Windows
build.bat
run.bat
```

`build.sh`/`build.bat` nunca cambian la versión (solo `python tools/hydra_project_tool.py bump` la sube), ejecutan la suite de tests real, y luego construyen un binario release.

Los subcomandos reales `route` y `mirror`:

```bash
./run.sh route --mode real --joint shoulder --position 0.5 --clear-distance 2.0
# SENT: recorded only, no controller is connected (nothing moved)

./run.sh route --mode real --joint shoulder --position 0.5
# BLOCKED: safety interlock refused to forward to real hardware (no twin risk report: a real command is not forwarded without one)

./run.sh route --mode real --joint shoulder --position 0.5 --collision-risk --distance 0.02
# BLOCKED: safety interlock refused to forward to real hardware (twin reports imminent collision at 0.020m)

./run.sh route --mode simulation --joint shoulder --position 0.5 --collision-risk --distance 0.02
# SENT: routed to HYDRA-UMC-TWIN (simulation)

./run.sh mirror --joint elbow --position -0.3
# MIRRORED: joint 'elbow' = -0.300000 shadowed into the twin

./run.sh route --mode real --joint shoulder --position 0.5 --clear-distance 2.0 --transport-timeout-ms 100 --transport-latency-ms 500
# TRANSPORT FAILURE: command was not confirmed delivered (transport timed out after 100ms)

./run.sh route --mode real --joint shoulder --position 0.5 --clear-distance 2.0 --transport-disconnected
# TRANSPORT FAILURE: command was not confirmed delivered (transport is disconnected)
```

`route` sale con `0` (enviado), `1` (bloqueado por el enclavamiento de seguridad - un resultado real y significativo, no un error), `2` (entrada inválida), o `3` (fallo de transporte - el enclavamiento lo permitió, pero la entrega no se confirmó). `mirror` sale con `0`, `2` o `3`.

La misma lógica de encaminamiento/reflejo también es accesible por HTTP JSON real:

```bash
./run.sh serve --addr 127.0.0.1 --port 8113
# [hil-bridge] HTTP API listening on 127.0.0.1:8113
# [hil-bridge] POST /route, POST /mirror, GET /stats

curl -X POST http://127.0.0.1:8113/route \
    -H 'Content-Type: application/json' \
    -d '{"mode":"simulation","joint":"shoulder","position":1.0}'
# "SentSimulation"
```

Ver [`docs/CLI_REFERENCE.md`](docs/CLI_REFERENCE.md) para el contrato completo de petición/respuesta de `POST /route`/`POST /mirror`/`GET /stats` - es el mismo binario que ejecuta la unidad `systemd/hydra-umc-hil-bridge.service` en una CM5 desplegada.

`Cargo.toml` no lleva crates externos todavía a propósito, más allá de `tiny_http`/`serde`/`serde_json` (la interfaz HTTP JSON real) - ver el comentario dentro del archivo para lo que se añade cuando empiece el trabajo real de transporte gRPC/WebSocket.

## 🩺 Resolución de problemas

| Ves | Porque | Haz |
|---|---|---|
| every command is blocked in real mode | No se dio la clave pública del gemelo | Da `--twin-public-key-file`; solo en banco, `--allow-unsigned-risk` |
| a certificate is refused | Tiene más de 2000 ms, está demasiado en el futuro, se repite o deja menos de 0,05 m de holgura | Haz que el gemelo firme uno nuevo para cada orden y mantén cerca los relojes de ambos lados |
| `415`, `413` | Falta el `Content-Type` o el cuerpo supera 16 KiB | Envía `Content-Type: application/json` y un cuerpo más pequeño |

## 📂 Estructura del repositorio

<p align="center">
  <img src="images/repository-structure.svg" alt="Repository structure of HYDRA-UMC-HIL-BRIDGE" width="100%">
</p>

<details>
<summary>Versión en texto del árbol</summary>

```text
HYDRA-UMC-HIL-BRIDGE/
├── src/
│   ├── bridge.rs                                decisiones de ruta y espejo
│   ├── certificate.rs                           el certificado de enclavamiento firmado (ed25519)
│   ├── interlock.rs limits.rs                   reglas de enclavamiento y límites de articulación URDF
│   ├── server.rs                                la API HTTP, trabajadores y el hilo vigilante
│   ├── collision_shadow.rs                      pregunta al gemelo una predicción de colisión, en sombra
│   ├── watchdog.rs                              para una articulación al vencer su concesión
│   ├── access.rs audit.rs                       token Bearer y el anillo de auditoría
│   └── protocol.rs main.rs                      formas de mensaje, CLI y arranque
├── docs/                                        la referencia de la línea de órdenes y el certificado de enclavamiento
├── tests/                                       pruebas del programa como proceso
├── systemd/                                     unidad de servicio para la CM5
├── tools/                                       ejecutor de compilación y pruebas, subida de versión, validador de CI, generadores y comprobaciones de README e imágenes
├── images/                                      Banner y capturas del README
├── .github/                                     flujo de CI y plantillas de incidencias
├── hydra-umc.project.json                       manifiesto: versión, madurez, familia
├── CHANGELOG.md                                 qué cambió en cada versión
├── build.sh build.bat                           scripts de compilación (nunca cambian la versión)
├── build-test.sh build-test.bat                 scripts de compilación (nunca cambian la versión)
├── test.sh test.bat                             ejecutan las pruebas
├── Cargo.toml / Cargo.lock                      paquete de Rust y dependencias fijadas
├── bump_version.py / bump_manifest_version.py   subida de versión explícita
├── run.sh run.bat                               arrancar el servicio
└── SECURITY.md SUPPORT.md CONTRIBUTING.md CODE_OF_CONDUCT.md LICENSE LICENSE.md
```

</details>

## 🗺️ Hoja de ruta y límites conocidos

**Límites conocidos hoy**

* **Fase 1:** Sincronización de Digital Twin con telemetría de hardware en tiempo real y latencia sub-10ms.
* **Fase 2:** Integración de Physics Replica con simuladores de grado industrial (Isaac Sim) y soporte para cuerpos deformables.
* **Fase 3:** Patrones de recuperación automatizados de Node Healing para failover descentralizado y detección temprana de degradación de sensores.
* **Fase 4:** Sincronización HIL multi-controlador (Swarm HIL) y soporte para generación de datos sintéticos fotorrealistas.

## 🌍 Idiomas

Este README y los documentos del repositorio existen en ocho idiomas: inglés, español, alemán, francés, italiano, japonés, chino y portugués (Portugal). Se escriben a la vez y el CI comprueba que los ocho ficheros tengan las mismas secciones y los mismos enlaces. Este repositorio no tiene pantalla ni catálogo de mensajes propios, así que no hay cadenas de interfaz que traducir.

## 🔗 Proyectos relacionados

Este proyecto es parte del ecosistema de robótica HYDRA-UMC del mismo autor (JuanenRac / Electro Hobby 3D). Vale la pena conocerlo, ya que una petición podría en realidad ser sobre alguno de estos en vez de sobre este repositorio.

**Proyecto Padre**
- **[HYDRA-UMC-TWIN](https://github.com/JuanenRac/HYDRA-UMC-TWIN)** — nodo de integración para el motor de gemelo digital, con un contrato real de sincronización por compatibilidad de versión; el padre del que este repositorio es un servicio de simulación específico, dentro de su propio motor de gemelo digital.

**Proyectos Hermanos** — los demás servicios de simulación del propio motor de gemelo digital de HYDRA-UMC-TWIN
- **[HYDRA-UMC-PHYSICS-REPLICA](https://github.com/JuanenRac/HYDRA-UMC-PHYSICS-REPLICA)** — cinemática directa real y validación de límites articulares sobre un subconjunto real de URDF.
- **[HYDRA-UMC-SYNTHETIC-DATA-GEN](https://github.com/JuanenRac/HYDRA-UMC-SYNTHETIC-DATA-GEN)** — generador real de escenas 2D procedurales con exportación de anotaciones YOLO/COCO.

**Directamente Relacionados**
- **[HYDRA-UMC-STUDIO](https://github.com/JuanenRac/HYDRA-UMC-STUDIO)** — panel de control web con visualización 3D multi-robot en tiempo real — una de las 3 interfaces cliente que pueden enviar comandos a través de este bridge como si fuera un robot físico, una vez exista un transporte real.
- **[HYDRA-UMC-SUITE](https://github.com/JuanenRac/HYDRA-UMC-SUITE)** — centro de mando de enjambre de escritorio (PySide6) para varios servidores a la vez, empaquetado como ejecutable independiente — una de las 3 interfaces cliente que pueden enviar comandos a través de este bridge como si fuera un robot físico, una vez exista un transporte real.
- **[HYDRA-UMC-ANDROID-CONTROL](https://github.com/JuanenRac/HYDRA-UMC-ANDROID-CONTROL)** — app nativa de control para Android con inicio de sesión biométrico y un compañero Wear OS emparejado — una de las 3 interfaces cliente que pueden enviar comandos a través de este bridge como si fuera un robot físico, una vez exista un transporte real.
- **[HYDRA-UMC-IOS-CONTROL](https://github.com/JuanenRac/HYDRA-UMC-IOS-CONTROL)** — app de control para iOS/iPadOS (SwiftUI) con sincronización en tiempo real por WebSocket — una de las 3 interfaces cliente que pueden enviar comandos a través de este bridge como si fuera un robot físico, una vez exista un transporte real.
- **[HYDRA-UMC-SERVER](https://github.com/JuanenRac/HYDRA-UMC-SERVER)** — el backend headless real (REST/WebSocket) con el que habla de verdad cada cliente de control — el backend detrás de esas 3 interfaces cliente, el controlador real al que finalmente apunta el propio `route --mode real` de este bridge una vez exista un transporte.

**También Forma Parte del Ecosistema**

*Hardware y Plataforma Base*
- **[HYDRA-UMC](https://github.com/JuanenRac/HYDRA-UMC)** — el diseño de la placa madre del brazo robótico: host NVIDIA Jetson Orin NX + STM32H757 de doble núcleo (la CM5 queda como banco piloto), pensado para coordinar hasta 8 brazos herramienta por CAN-OTA/SPI-OTA (firmware en fase temprana; todavía no hay ninguna placa poblada).
- **[HYDRA-UMC-OS](https://github.com/JuanenRac/HYDRA-UMC-OS)** — capa de producto reproducible sobre Raspberry Pi OS para el CM5: agente de solo lectura, config/perfiles validados, aprovisionamiento WiFi de primer contacto.
- **[HYDRA-UMC-SDK](https://github.com/JuanenRac/HYDRA-UMC-SDK)** — el contrato JSON-Schema compartido y la barrera de software de puerta de trabajos contra la que cada bridge valida sus comandos (no es una función de seguridad certificada).
- **[HYDRA-UMC-CONNECTOR-HUB](https://github.com/JuanenRac/HYDRA-UMC-CONNECTOR-HUB)** — registro declarativo y validador de manifiestos de adaptador para conectores de máquinas externas; extiende la propia idea de contrato del SDK a máquinas externas sin sustituir a los proyectos de pasarela industrial.

*Backend Central y Clientes*
- **[HYDRA-UMC-DSI](https://github.com/JuanenRac/HYDRA-UMC-DSI)** — interfaz táctil nativa para la pantalla táctil DSI de 7" a bordo, embebida en el propio CM5.
- **[HYDRA-UMC-EDITOR-URDF](https://github.com/JuanenRac/HYDRA-UMC-EDITOR-URDF)** — creador/editor gráfico de URDF de escritorio que envía los modelos terminados al propio catálogo de STUDIO.
- **[HYDRA-UMC-EDITOR-STL](https://github.com/JuanenRac/HYDRA-UMC-EDITOR-STL)** — editor de escritorio de modelos STL, que transforma/reemplaza/quita/añade piezas reales en el mismo catálogo de modelos que también edita HYDRA-UMC-EDITOR-URDF.
- **[HYDRA-UMC-BRIDGE-AMR](https://github.com/JuanenRac/HYDRA-UMC-BRIDGE-AMR)** — barrera de coordinación para flotas AGV/AMR mediante un publicador MQTT VDA 5050 (probado solo contra una flota emulada).
- **[HYDRA-UMC-BRIDGE-CNC](https://github.com/JuanenRac/HYDRA-UMC-BRIDGE-CNC)** — coordinador de alto nivel para celdas CNC con acceso a estado/bytes de control GRBL (probado solo contra un emulador).
- **[HYDRA-UMC-BRIDGE-DROIDS](https://github.com/JuanenRac/HYDRA-UMC-BRIDGE-DROIDS)** — barrera de coordinación para droides con patas/humanoides, con un emisor de comandos para Boston Dynamics Spot (probado solo contra un emulador).
- **[HYDRA-UMC-BRIDGE-LASER](https://github.com/JuanenRac/HYDRA-UMC-BRIDGE-LASER)** — coordinador de celdas láser que lee 3 señales GPIO de llave/carcasa/enclavamiento (probado solo contra un chip simulado; no puede armar ni disparar un láser).
- **[HYDRA-UMC-BRIDGE-OPENPNP](https://github.com/JuanenRac/HYDRA-UMC-BRIDGE-OPENPNP)** — coordinador de alto nivel seguro para el flujo de placas de pick-and-place OpenPnP.
- **[HYDRA-UMC-BRIDGE-PRINTER3D](https://github.com/JuanenRac/HYDRA-UMC-BRIDGE-PRINTER3D)** — barrera de coordinación segura para impresoras 3D Moonraker/Klipper, con comandos de trabajo reales y controlados.
- **[HYDRA-UMC-BRIDGE-ROS2](https://github.com/JuanenRac/HYDRA-UMC-BRIDGE-ROS2)** — coordinador con un transporte ROS 2 rclpy importado de forma perezosa (todavía no ejecutado contra una instalación de ROS 2).
- **[HYDRA-UMC-BRIDGE-UAV](https://github.com/JuanenRac/HYDRA-UMC-BRIDGE-UAV)** — barrera de coordinación para UAV equipados con cámara, con un emisor de comandos MAVLink (probado solo contra un emulador).

*Plataforma de Herramientas URTC*
- **[URTC](https://github.com/JuanenRac/URTC)** — firmware para la placa física del Universal Robot Tool Controller, más de 25 perfiles de herramienta por bus CAN.
- **[URTC-FLASHER](https://github.com/JuanenRac/URTC-FLASHER)** — herramienta de escritorio con GUI para flashear placas URTC, CAN-OTA más SWD/JTAG de chip completo.
- **[URTC-TESTER](https://github.com/JuanenRac/URTC-TESTER)** — herramienta de escritorio de diagnóstico CAN-bus en vivo para placas URTC, un panel por perfil de herramienta.
- **[URTC-WEB-STUDIO](https://github.com/JuanenRac/URTC-WEB-STUDIO)** — alternativa basada en navegador a URTC-TESTER mediante la Web Serial API, sin instalación local.
- **[URTC-GATEWAY](https://github.com/JuanenRac/URTC-GATEWAY)** — pasarela delante del bus CAN de URTC: lista de identificadores permitidos, límite de tasa y clave de sesión; software probado en ordenador, aún no en un bus real.

*Nodo IA de Visión (Hailo-8)*
- **[HYDRA-UMC-VISION-NODE](https://github.com/JuanenRac/HYDRA-UMC-VISION-NODE)** — nodo de integración para el pipeline de visión Hailo-8, con una comprobación real de disponibilidad de hardware por etapa.
- **[HYDRA-UMC-DETECTION-HEF](https://github.com/JuanenRac/HYDRA-UMC-DETECTION-HEF)** — registro real de modelos compilados con verificación de carga segura por arquitectura Hailo/checksum.
- **[HYDRA-UMC-VISION-STREAMER](https://github.com/JuanenRac/HYDRA-UMC-VISION-STREAMER)** — generador real de pipeline GStreamer + config MediaMTX, con una frontera de integración HailoRT real.
- **[HYDRA-UMC-VISUAL-SERVOING-API](https://github.com/JuanenRac/HYDRA-UMC-VISUAL-SERVOING-API)** — ley de corrección Position-Based Visual Servoing con autorización condicionada al estado de zona; todavía sin estimación de pose por cámara.
- **[HYDRA-UMC-SAFETY-ZONES](https://github.com/JuanenRac/HYDRA-UMC-SAFETY-ZONES)** — lógica v0 de invasión de zona, vigencia de calibración y solicitud de E-STOP que toma las posiciones de los objetos de un fichero; ningún detector la alimenta y todavía no hay un E-STOP físico conectado.

*Nodo IA Cognitivo (Hailo-10)*
- **[HYDRA-UMC-COGNITIVE-NODE](https://github.com/JuanenRac/HYDRA-UMC-COGNITIVE-NODE)** — nodo de integración para el pipeline cognitivo Hailo-10 (orquestación de LLM/VLA/voz).
- **[HYDRA-UMC-VLA-ENGINE](https://github.com/JuanenRac/HYDRA-UMC-VLA-ENGINE)** — codificación/decodificación real de tokens de acción y generación de trayectoria para un modelo Vision-Language-Action.
- **[HYDRA-UMC-VOICE-UI](https://github.com/JuanenRac/HYDRA-UMC-VOICE-UI)** — front-end de voz real (VAD + analizador de intención) con un relé a Watch acotado y con confirmación.
- **[HYDRA-UMC-SEMANTIC-PLANNER](https://github.com/JuanenRac/HYDRA-UMC-SEMANTIC-PLANNER)** — descomposición real de tareas basada en reglas y recuperación semántica de errores sobre códigos de error del MCU.
- **[HYDRA-UMC-DOCS-QA](https://github.com/JuanenRac/HYDRA-UMC-DOCS-QA)** — búsqueda real de documentos TF-IDF (solo librería estándar) sobre los propios documentos Markdown de este ecosistema.
- **[HYDRA-UMC-LOCAL-TECHNICIAN](https://github.com/JuanenRac/HYDRA-UMC-LOCAL-TECHNICIAN)** — técnico de mantenimiento con IA local y con puertas de política para el propio ecosistema - observa, diagnostica y propone arreglos; los dos niveles de riesgo más altos están deliberadamente sin implementar todavía.

*Orquestación y Enjambre*
- **[HYDRA-UMC-ORCHESTRATOR](https://github.com/JuanenRac/HYDRA-UMC-ORCHESTRATOR)** — nodo de integración con un contrato real de informe de salud gRPC/Protobuf y una máquina de estados de misión.
- **[HYDRA-UMC-JOB-DISPATCHER](https://github.com/JuanenRac/HYDRA-UMC-JOB-DISPATCHER)** — cola de trabajos real basada en prioridad con deduplicación, sobre una API HTTP real.
- **[HYDRA-UMC-NODE-HEALING](https://github.com/JuanenRac/HYDRA-UMC-NODE-HEALING)** — watchdog de salud de flota real basado en gRPC, con reintento/backoff y detección de discrepancia de identidad.
- **[HYDRA-UMC-PATH-PLANNER-3D](https://github.com/JuanenRac/HYDRA-UMC-PATH-PLANNER-3D)** — planificador de rutas 3D real basado en RRT, con validación real de colisión de obstáculos/espacio de trabajo.
- **[HYDRA-UMC-SWARM-SYNC](https://github.com/JuanenRac/HYDRA-UMC-SWARM-SYNC)** — sincronización de estado real mediante CRDT LWW-Element-Map, con pruebas de propiedades para convergencia multi-celda.

*Datos y Analítica*
- **[HYDRA-UMC-DATALAKE](https://github.com/JuanenRac/HYDRA-UMC-DATALAKE)** — almacén de series temporales real respaldado por sqlite3, con una API HTTP real de ingesta/consulta.
- **[HYDRA-UMC-ANOMALY-DETECTOR](https://github.com/JuanenRac/HYDRA-UMC-ANOMALY-DETECTOR)** — detector de anomalías real basado en FFT + línea base estadística, con monitorización de deriva.
- **[HYDRA-UMC-PRODUCTION-REPORTS](https://github.com/JuanenRac/HYDRA-UMC-PRODUCTION-REPORTS)** — cálculo real de OEE/disponibilidad sobre el histórico de DATALAKE, con exportación CSV reproducible.
- **[HYDRA-UMC-TELEMETRY-COLLECTOR](https://github.com/JuanenRac/HYDRA-UMC-TELEMETRY-COLLECTOR)** — pipeline real de ingesta CAN/WebSocket hacia DATALAKE, con deduplicación por secuencia.

*Pasarela Industrial*
- **[HYDRA-UMC-GATEWAY-INDUSTRIAL](https://github.com/JuanenRac/HYDRA-UMC-GATEWAY-INDUSTRIAL)** — nodo de integración que retransmite a protocolos industriales, con una capa real de lista blanca de comandos/contrapresión.
- **[HYDRA-UMC-OPCUA-SERVER](https://github.com/JuanenRac/HYDRA-UMC-OPCUA-SERVER)** — espacio de direcciones OPC-UA real, verificado con una sesión de cliente real del protocolo binario.
- **[HYDRA-UMC-MQTT-BROKER](https://github.com/JuanenRac/HYDRA-UMC-MQTT-BROKER)** — broker MQTT real con autenticación por cliente opcional y ACL de tópicos.
- **[HYDRA-UMC-MTCONNECT-ADAPTER](https://github.com/JuanenRac/HYDRA-UMC-MTCONNECT-ADAPTER)** — endpoints XML reales `/probe` y `/current` de MTConnect, con salida en modo degradado.

*Herramientas Complementarias y Operaciones del Ecosistema*
- **[HYDRA-UMC-DASHBOARD-AI](https://github.com/JuanenRac/HYDRA-UMC-DASHBOARD-AI)** — paneles de Resúmenes Inteligentes y Resaltado de Anomalías sobre DATALAKE/ANOMALY-DETECTOR, con un respaldo estadístico honesto.
- **[HYDRA-UMC-TOOL-CLI](https://github.com/JuanenRac/HYDRA-UMC-TOOL-CLI)** — CLI de flota con un contrato real y estable de códigos de salida, cliente real y en vivo de la propia API de HYDRA-UMC-SERVER.
- **[HYDRA-UMC-WATCH](https://github.com/JuanenRac/HYDRA-UMC-WATCH)** — app compañera de WearOS con patrones de alerta háptica y un relé de voz al teléfono emparejado (todavía no ejecutada en un reloj físico).
- **[URTC-SMART-RACK](https://github.com/JuanenRac/URTC-SMART-RACK)** — firmware para un rack de montaje de placas con decodificación real de ID de herramienta y lógica de precalentamiento Smart Idle.
- **[URTC-VISION-TOOL](https://github.com/JuanenRac/URTC-VISION-TOOL)** — firmware más un compañero de visión real en Python para un cabezal de inspección térmica/RGB.
- **[HYDRA-UMC-UPDATER](https://github.com/JuanenRac/HYDRA-UMC-UPDATER)** — herramienta administrativa de escritorio que descubre, clona y actualiza cada repositorio de este ecosistema.
- **[HYDRA-UMC-OS-REBUILDER](https://github.com/JuanenRac/HYDRA-UMC-OS-REBUILDER)** — herramienta de escritorio Windows/Linux que construye una imagen de la CM5 lista para grabar, precargada con las versiones más actuales del ecosistema, con configuración de primer arranque de Wi-Fi/usuario/SSH al estilo de Raspberry Pi Imager.
- **[HYDRA-UMC-OPS-AGENT](https://github.com/JuanenRac/HYDRA-UMC-OPS-AGENT)** — coordinador de incidencias de mantenimiento: un rol edge de bajo privilegio recopila un snapshot de inventario/salud saneado, un rol control-plane lo renderiza de solo lectura y pide a un proveedor de IA que sugiera un diagnóstico - nunca aplica un parche ni despliega nada.
- **[HYDRA-UMC-DEV-SERVER](https://github.com/JuanenRac/HYDRA-UMC-DEV-SERVER)** — host de desarrollo reproducible (Raspberry Pi 5 / CM5) que almacena el código del ecosistema y ejecuta tareas acotadas de compilación/pruebas bajo una cola duradera; un rol de desarrollo dedicado, explícitamente distinto de un CM5 operativo.

## 📚 Documentación

Dónde leer más:

* [docs/CLI_REFERENCE.md](docs/CLI_REFERENCE.md) - cada opción de la línea de órdenes, las rutas HTTP y sus errores
* [docs/INTERLOCK_CERTIFICATE.md](docs/INTERLOCK_CERTIFICATE.md) - qué dice el certificado de enclavamiento firmado y cómo se comprueba
* [Base de seguridad del ecosistema](https://github.com/JuanenRac/HYDRA-UMC-DOCS/blob/main/docs/SECURITY_BASELINE.md)
* [Modelo de amenazas del ecosistema](https://github.com/JuanenRac/HYDRA-UMC-DOCS/blob/main/docs/THREAT_MODEL.md)
* [Historial de cambios de este repositorio](CHANGELOG.md)
* [Licencia de este repositorio](LICENSE.md)

## 🤝 Contribuir y comunidad

* Antes de un pull request ejecuta `HYDRA_UMC_CI=1 py -3 tools/ci_validate.py` (o `HYDRA_UMC_CI=1 python3 tools/ci_validate.py`): debe imprimir `CI_VALIDATION=PASS`. No ejecutes `build.sh` ni `build.bat` para esta comprobación; compilar no es comprobar.
* Los ocho README se escriben desde una sola fuente en HYDRA-UMC-DOCS; no los edites a mano. Cambia la fuente y vuelve a escribirlos con `tools/make_readmes.py`.
* No afirmes en un README lo que no se ha ejecutado: di «simulado» o «sin probar en hardware» cuando esa sea la verdad.
* Mira [CONTRIBUTING.md](CONTRIBUTING.md), el [código de conducta](CODE_OF_CONDUCT.md), [SECURITY.md](SECURITY.md) y [SUPPORT.md](SUPPORT.md).

## 👤 AUTOR

**JuanenRac (Electro Hobby 3D)** · electrohobby3d@gmail.com

## 📜 LICENCIA

GPL-3.0-or-later - [LICENSE](LICENSE).
