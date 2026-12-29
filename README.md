# PC Control Deck

Aplicación de escritorio nativa para Windows 11 que convierte uno o varios teléfonos Android en paneles de control personalizables al estilo *Stream Deck*. Construida con **Rust + Slint** para un bajo consumo de recursos en segundo plano y una interfaz moderna sin tecnologías web.

---

## Estado actual del proyecto

El proyecto se encuentra en la **Etapa de arquitectura de plugins y ejecución nativa de acciones**, con una interfaz modular en Slint y el primer módulo funcional completo (**Spotify**).

### Funcionalidades implementadas
- **Interfaz nativa modular en Slint:** Arquitectura dividida por responsabilidades (`types`, `components` y `panels`) con tema oscuro y ventana inicial en proporción **16:9** (`1024×576`).
- **Estado inicial sin dispositivo conectado:** Arranca en espera de conexión móvil, permitiendo preconfigurar paneles en un lienzo de relación de aspecto **20:9** (y **9:20** en vertical).
- **Gestión de dispositivos preparada:** Selector de múltiples teléfonos, indicador visual de estado de conexión y edición del nombre del dispositivo/perfil desde la barra superior.
- **Cuadrícula dinámica configurable:** Inicia con **8 espacios vacíos (4×2)** en horizontal. Permite agregar y eliminar botones dinámicamente (adaptándose entre **4 columnas** en horizontal y **2 columnas** en vertical).
- **Control manual de scroll con alerta modal:** Sin scroll automático; al intentar superar los **12 botones** en cualquier orientación, una ventana flotante solicita elegir si habilitar el deslizamiento **hacia abajo** o **hacia la derecha**. Al reducir la cantidad a 12 o menos, el scroll se desactiva automáticamente.
- **Arquitectura de plugins (`ActionPlugin`):** Sistema modular en `src/actions/` donde cada aplicación vive en su propio archivo independiente y se renderiza automáticamente como un acordeón desplegable (`AppAccordion`) en la barra lateral.
- **Drag & Drop y asignación de acciones:** Permite arrastrar acciones desde el sidebar hacia cualquier botón del deck (o asignar mediante clic + clic) usando IDs de plugins desacoplados de la UI.
- **Menú contextual en botones:** Clic derecho sobre cualquier botón ocupado para desplegar la opción **Quitar acción** y restaurarlo a estado vacío.
- **Integración nativa con Windows 11 (Spotify):**
  - Apertura de la aplicación mediante el protocolo nativo (`spotify:`).
  - Controles multimedia globales (**Play / Pause**, **Siguiente**, **Anterior**) usando `windows-sys` (`SendInput`), funcionando incluso con la ventana minimizada o en segundo plano.

---

## Estructura del proyecto

```text
src/
├── actions/
│   ├── input.rs             # Helper nativo de Windows 11 (SendInput)
│   ├── mod.rs               # Trait ActionPlugin y registro del catálogo
│   └── spotify.rs           # Plugin de Spotify (abrir app y teclas multimedia)
└── main.rs                  # Estado, sincronización con Slint y ejecución de acciones

ui/
├── components/
│   ├── action_item.slint    # Botón arrastrable de acción
│   ├── app_accordion.slint  # Acordeón desplegable por aplicación
│   ├── deck_slot.slint      # Botón individual del deck (con clic derecho)
│   └── tool_button.slint    # Botón de barra de herramientas
├── panels/
│   ├── action_sidebar.slint # Panel lateral de acciones y categorías
│   ├── deck_canvas.slint    # Lienzo dinámico del deck (20:9 / 9:20)
│   ├── scroll_dialog.slint  # Modal para elegir dirección de scroll
│   ├── status_bar.slint     # Barra inferior de estado
│   └── top_bar.slint        # Barra superior (dispositivos)
├── appwindow.slint          # Ventana principal
└── types.slint              # Estructuras compartidas (ButtonData, ActionDef, ActionGroup)