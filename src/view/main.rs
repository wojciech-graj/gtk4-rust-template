use std::{cell::RefCell, rc::Rc};

use gtk::{prelude::ButtonExt, ApplicationWindow, Button, SpinButton};

use crate::presenter::main::MainPresenter;

use super::WindowExt;

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct MainView {
    pub window: ApplicationWindow,
    pub duration: SpinButton,
    pub sleep: Button,
}

impl MainView {
    pub fn new(builder: &gtk::Builder) -> Self {
        Self {
            window: builder.object("main_window").unwrap(),
            duration: builder.object("duration_spin_button").unwrap(),
            sleep: builder.object("sleep_button").unwrap(),
        }
    }

    pub fn connect_signals(&self, presenter: &Rc<RefCell<MainPresenter>>) {
        self.sleep.connect_clicked(glib::clone!(
            #[weak]
            presenter,
            move |_| {
                presenter.borrow().on_sleep_clicked();
            }
        ));
    }

    pub fn success(&self) {
        self.window.alert("Success", "");
    }
}
