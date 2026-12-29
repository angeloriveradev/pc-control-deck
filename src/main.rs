use slint::{Color, ModelRc, SharedString, VecModel};
use std::cell::RefCell;
use std::rc::Rc;

slint::include_modules!();

struct Device {
    name: String,
    connected: bool,
    buttons: Vec<ButtonData>,
}

fn create_empty_slot(id: i32) -> ButtonData {
    ButtonData {
        id,
        label: SharedString::from(""),
        subtitle: SharedString::from(""),
        color: Color::from_rgb_u8(59, 130, 246),
        is_empty: true,
    }
}

fn default_grid(count: i32) -> Vec<ButtonData> {
    (1..=count).map(create_empty_slot).collect()
}

fn main() -> Result<(), slint::PlatformError> {
    let ui = AppWindow::new()?;

    // Centrar ventana 1024x576 en un monitor 1280x720 (Y ajustado por barra de título y tareas)
    ui.window()
        .set_position(slint::PhysicalPosition::new(128, 35));

    let state = Rc::new(RefCell::new(vec![Device {
        name: "Sin dispositivo conectado".to_string(),
        connected: false,
        buttons: default_grid(8),
    }]));

    let current_idx = Rc::new(RefCell::new(0usize));

    let sync_ui = {
        let state = Rc::clone(&state);
        let current_idx = Rc::clone(&current_idx);
        let ui_handle = ui.as_weak();
        move || {
            if let Some(ui) = ui_handle.upgrade() {
                let devices = state.borrow();
                let idx = *current_idx.borrow();

                let names: Vec<SharedString> = devices
                    .iter()
                    .map(|d| SharedString::from(d.name.as_str()))
                    .collect();
                ui.set_devices(ModelRc::from(Rc::new(VecModel::from(names))));
                ui.set_current_device_index(idx as i32);
                ui.set_current_device_name(SharedString::from(devices[idx].name.as_str()));
                ui.set_is_connected(devices[idx].connected);

                let btns = devices[idx].buttons.clone();
                ui.set_buttons(ModelRc::from(Rc::new(VecModel::from(btns))));
            }
        }
    };

    sync_ui();

    // Cambiar entre dispositivos
    {
        let current_idx = Rc::clone(&current_idx);
        let sync_ui = sync_ui.clone();
        ui.on_device_selected(move |idx| {
            *current_idx.borrow_mut() = idx as usize;
            sync_ui();
        });
    }

    // Renombrar dispositivo
    {
        let state = Rc::clone(&state);
        let current_idx = Rc::clone(&current_idx);
        let sync_ui = sync_ui.clone();
        let ui_handle = ui.as_weak();
        ui.on_device_renamed(move |new_name| {
            let trimmed = new_name.trim();
            if !trimmed.is_empty() {
                let idx = *current_idx.borrow();
                state.borrow_mut()[idx].name = trimmed.to_string();
                sync_ui();
                if let Some(ui) = ui_handle.upgrade() {
                    ui.set_status_text(SharedString::from(format!(
                        "Nombre actualizado a: {}",
                        trimmed
                    )));
                }
            }
        });
    }

    // Agregar botón (si supera 12 sin scroll en cualquier orientación, muestra el modal)
    {
        let state = Rc::clone(&state);
        let current_idx = Rc::clone(&current_idx);
        let sync_ui = sync_ui.clone();
        let ui_handle = ui.as_weak();
        ui.on_add_slot(move || {
            if let Some(ui) = ui_handle.upgrade() {
                let idx = *current_idx.borrow();
                let count = state.borrow()[idx].buttons.len();
                let scroll_mode = ui.get_scroll_mode().to_string();

                if count >= 12 && scroll_mode == "none" {
                    ui.set_show_scroll_dialog(true);
                    return;
                }

                let next_id = {
                    let mut devices = state.borrow_mut();
                    let id = devices[idx].buttons.len() as i32 + 1;
                    devices[idx].buttons.push(create_empty_slot(id));
                    id
                };
                sync_ui();
                ui.set_status_text(SharedString::from(format!(
                    "Botón #{} agregado",
                    next_id
                )));
            }
        });
    }

    // El usuario eligió dirección de scroll en la alerta flotante
    {
        let state = Rc::clone(&state);
        let current_idx = Rc::clone(&current_idx);
        let sync_ui = sync_ui.clone();
        let ui_handle = ui.as_weak();
        ui.on_choose_scroll_direction(move |direction| {
            if let Some(ui) = ui_handle.upgrade() {
                ui.set_scroll_mode(direction.clone());
                ui.set_show_scroll_dialog(false);

                let idx = *current_idx.borrow();
                let next_id = {
                    let mut devices = state.borrow_mut();
                    let id = devices[idx].buttons.len() as i32 + 1;
                    devices[idx].buttons.push(create_empty_slot(id));
                    id
                };
                sync_ui();

                let dir_label = if direction == "horizontal" {
                    "hacia la derecha"
                } else {
                    "hacia abajo"
                };
                ui.set_status_text(SharedString::from(format!(
                    "Scroll {} habilitado • Botón #{} agregado",
                    dir_label, next_id
                )));
            }
        });
    }

    // Cancelar alerta flotante
    {
        let ui_handle = ui.as_weak();
        ui.on_cancel_scroll_dialog(move || {
            if let Some(ui) = ui_handle.upgrade() {
                ui.set_show_scroll_dialog(false);
                ui.set_status_text(SharedString::from(
                    "Se canceló el botón #13 (scroll desactivado)",
                ));
            }
        });
    }

    // Quitar último botón (si vuelve a 12 o menos, vuelve a desactivar el scroll)
    {
        let state = Rc::clone(&state);
        let current_idx = Rc::clone(&current_idx);
        let sync_ui = sync_ui.clone();
        let ui_handle = ui.as_weak();
        ui.on_remove_slot(move || {
            let idx = *current_idx.borrow();
            let (removed, remaining) = {
                let mut devices = state.borrow_mut();
                if devices[idx].buttons.len() > 1 {
                    devices[idx].buttons.pop();
                    (true, devices[idx].buttons.len())
                } else {
                    (false, devices[idx].buttons.len())
                }
            };
            sync_ui();
            if let Some(ui) = ui_handle.upgrade() {
                if remaining <= 12 && ui.get_scroll_mode() != "none" {
                    ui.set_scroll_mode(SharedString::from("none"));
                }
                let msg = if removed {
                    "Último botón eliminado"
                } else {
                    "Debe quedar al menos 1 botón"
                };
                ui.set_status_text(SharedString::from(msg));
            }
        });
    }

    // Cambiar orientación 20:9 Horizontal <-> 9:20 Vertical
    {
        let ui_handle = ui.as_weak();
        ui.on_toggle_orientation(move || {
            if let Some(ui) = ui_handle.upgrade() {
                let portrait = !ui.get_is_portrait();
                ui.set_is_portrait(portrait);
                ui.set_status_text(SharedString::from(if portrait {
                    "Vista cambiada a Vertical 9:20 (2 columnas)"
                } else {
                    "Vista cambiada a Horizontal 20:9 (4 columnas)"
                }));
            }
        });
    }

    // Clic en un espacio
    {
        let ui_handle = ui.as_weak();
        ui.on_slot_clicked(move |id| {
            if let Some(ui) = ui_handle.upgrade() {
                ui.set_status_text(SharedString::from(format!(
                    "Espacio #{} seleccionado — listo para asignar aplicación o enlace",
                    id
                )));
            }
        });
    }

    ui.run()
}