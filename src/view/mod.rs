use anyhow::{Error, Result};
use glib::{
    clone::{Downgrade, Upgrade},
    object::IsA,
};
use gtk::{
    prelude::{GtkWindowExt, WidgetExt},
    AlertDialog, Application, ApplicationWindow, Window,
};
use main::MainView;

pub mod main;

const MAIN_WINDOW_UI: &str = include_str!("gtk4-template.ui");

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct View {
    pub window: ApplicationWindow,
    pub main_page: MainView,
}

impl View {
    pub fn new(app: &Application) -> Self {
        let builder = gtk::Builder::from_string(MAIN_WINDOW_UI);

        let main_window: ApplicationWindow = builder.object("main_window").unwrap();
        main_window.set_application(Some(app));

        Self {
            window: builder.object("main_window").unwrap(),
            main_page: MainView::new(&builder),
        }
    }

    pub fn error(&self, e: Error) {
        Err::<(), _>(e).raise(&self.window);
    }
}

pub trait ResultExt {
    type Item;

    fn raise(self, window: impl WindowExt) -> Option<Self::Item>;
}

impl<T> ResultExt for Result<T> {
    type Item = T;

    fn raise(self, window: impl WindowExt) -> Option<Self::Item> {
        match self {
            Ok(ok) => Some(ok),
            Err(e) => {
                window.alert("Error", e.to_string());
                None
            }
        }
    }
}

pub trait WindowExt {
    fn alert(&self, message: impl AsRef<str> + 'static, detail: impl AsRef<str> + 'static);
}

impl<T> WindowExt for T
where
    T: Downgrade,
    T::Weak: 'static,
    <T::Weak as Upgrade>::Strong: WidgetExt + IsA<Window>,
{
    fn alert(&self, message: impl AsRef<str> + 'static, detail: impl AsRef<str> + 'static) {
        glib::spawn_future_local(glib::clone!(
            #[weak(rename_to = window)]
            self,
            async move {
                window.set_sensitive(false);
                AlertDialog::builder()
                    .message(message.as_ref())
                    .detail(detail.as_ref())
                    .build()
                    .choose_future(Some(&window))
                    .await
                    .unwrap();
                window.set_sensitive(true);
            }
        ));
    }
}
