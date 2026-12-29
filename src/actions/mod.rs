use slint::{Color, SharedString};

pub mod input;
pub mod spotify;

/// Contrato común para cada aplicación o acción independiente.
pub trait ActionPlugin {
    fn id(&self) -> &'static str;
    fn label(&self) -> &'static str;
    fn subtitle(&self) -> &'static str;
    /// Categoría en el sidebar:"apps" o "web"
    fn category(&self) -> &'static str;
    /// Nombre del grupo desplegable en el sidebar (ej. "Spotify")
    fn group(&self) -> &'static str;
    fn color(&self) -> (u8, u8, u8);

    /// Lógica real que se ejecuta al activar este botón en Windows 11.
    #[allow(dead_code)]
    fn execute(&self) -> Result<SharedString, String>;

    fn slint_color(&self) -> Color {
        let (r, g, b) = self.color();
        Color::from_rgb_u8(r, g, b)
    }
}

/// Registra aquí todas las acciones de tus archivos independientes.
pub fn catalog() -> Vec<Box<dyn ActionPlugin>> {
    let mut all: Vec<Box<dyn ActionPlugin>> = Vec::new();
    all.extend(spotify::actions());
    all
}

pub fn find_by_id(id: &str) -> Option<Box<dyn ActionPlugin>> {
    catalog().into_iter().find(|a| a.id() == id)
}