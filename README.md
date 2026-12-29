# PC Control Deck

Aplicación de escritorio nativa para Windows 11 que convierte uno o varios teléfonos Android en paneles de control personalizables al estilo *Stream Deck*. Construida con **Rust + Slint** para un bajo consumo de recursos en segundo plano y una interfaz moderna sin tecnologías web.

---

## Estado actual del proyecto

El proyecto se encuentra en la **Etapa Arquitectura de interfaz y simulador de lienzo**, con una estructura modular en Slint lista para escalar.

### Funcionalidades implementadas
* **Interfaz nativa modular en Slint:** Arquitectura dividida por responsabilidades (`types`, `components` y `panels`) con tema oscuro y ventana inicial en proporción **16:9** (`1024×576`).
* **Estado inicial sin dispositivo conectado:** Arranca en espera de conexión móvil, permitiendo preconfigurar paneles en un lienzo de relación de aspecto **20:9** (y **9:20** en vertical).
* **Gestión de dispositivos preparada:** Selector de múltiples teléfonos, indicador visual de estado de conexión y edición del nombre del dispositivo/perfil desde la barra superior.
* **Cuadrícula dinámica configurable:** Inicia con **8 espacios vacíos (4×2)** en horizontal. Permite agregar y eliminar botones dinámicamente (adaptándose entre **4 columnas** en horizontal y **2 columnas** en vertical).
* **Control manual de scroll con alerta modal:** Sin scroll automático; al intentar superar los **12 botones** en cualquier orientación, una ventana flotante solicita elegir si habilitar el deslizamiento **hacia abajo** o **hacia la derecha**. Al reducir la cantidad a 12 o menos, el scroll se desactiva automáticamente.

---

## Stack tecnológico

* **Aplicación de escritorio (Windows 11):** Rust (`edition = "2024"`) + Slint UI.
* **Núcleo del sistema:** Rust (gestión de estado, ejecución de acciones, persistencia y servidor local).
* **Aplicación móvil (próxima etapa):** Kotlin + Jetpack Compose (Android).

---

## Arquitectura del proyecto

```text
pc-control-deck/
├── Cargo.toml
├── build.rs
├── src/
│   └── main.rs                  # Punto de entrada, estado en memoria y enlace con Slint
└── ui/
    ├── appwindow.slint          # Ensamblador principal de la interfaz y callbacks
    ├── types.slint              # Estructuras de datos compartidas (ButtonData)
    ├── components/              # Componentes pequeños reutilizables
    │   ├── deck_slot.slint      # Casilla interactiva de la cuadrícula
    │   └── tool_button.slint    # Botón estilizado de herramientas
    └── panels/                  # Secciones principales de la interfaz
        ├── top_bar.slint        # Estado de conexión, nombre editable y selector de dispositivo
        ├── deck_canvas.slint    # Lienzo 20:9 / 9:20, controles y modos de scroll
        ├── scroll_dialog.slint  # Modal de selección de dirección de scroll (>12 botones)
        └── status_bar.slint     # Barra inferior de estado y contador de botones