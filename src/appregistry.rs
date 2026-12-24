use gio::glib::GString;
use gio::prelude::*;

pub fn linux_registry() -> Vec<GString> {
    let applications = gio::AppInfo::all();
    let mut app_names: Vec<GString> = Vec::new();

    for app in applications {
        app_names.push(app.name());
    }
    app_names
}
