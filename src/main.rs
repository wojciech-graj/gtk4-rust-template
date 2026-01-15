#![deny(
    clippy::pedantic,
    clippy::nursery,
    clippy::suspicious,
    clippy::complexity,
    clippy::perf,
    clippy::style
)]
#![allow(clippy::missing_panics_doc)]

use std::{
    rc::Rc,
    sync::{Arc, OnceLock},
};

use glib::{ExitCode, GlibLogger, GlibLoggerDomain, GlibLoggerFormat};
use gtk::{
    gio::prelude::{ApplicationExt, ApplicationExtManual},
    prelude::WidgetExt,
    Application,
};
use model::Model;
use presenter::Presenter;
use tokio::{
    runtime::Runtime,
    sync::{mpsc, Mutex},
};
use view::View;

mod model;
mod presenter;
mod view;
mod view_model;

const APPLICATION_ID: &str = "net.w-graj.gtk4-template";
const LOGGER: GlibLogger =
    GlibLogger::new(GlibLoggerFormat::Structured, GlibLoggerDomain::CrateTarget);

pub fn runtime() -> &'static Runtime {
    static RUNTIME: OnceLock<Runtime> = OnceLock::new();
    RUNTIME.get_or_init(|| Runtime::new().expect("failed to set up tokio runtime"))
}

fn main() -> ExitCode {
    log::set_logger(&LOGGER).unwrap();
    log::set_max_level(log::LevelFilter::Debug);

    let app = Application::builder()
        .application_id(APPLICATION_ID)
        .build();
    app.connect_activate(build_ui);
    app.run()
}

fn build_ui(app: &Application) {
    let view = View::new(app);
    let (send, recv) = mpsc::channel(8);
    let model = Arc::new(Mutex::new(Model::new(send)));
    let presenter = Rc::new(Presenter::new(view.clone(), recv, model));

    // Connect the lifetime of the presenter to that of the main window
    view.window.connect_destroy(glib::clone!(
        #[strong]
        presenter,
        move |_| {
            let _presenter = &presenter;
        }
    ));
}
