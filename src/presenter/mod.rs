use std::{cell::RefCell, rc::Rc, sync::Arc};

use gtk::prelude::GtkWindowExt;
use main::MainPresenter;
use tokio::sync::{mpsc::Receiver, Mutex};

use crate::{
    model::{Event, Model},
    view::View,
};

pub mod main;

#[derive(Clone, Debug)]
pub struct Presenter {
    view: View,
    main: Rc<RefCell<MainPresenter>>,
}

impl Presenter {
    pub fn new(view: View, mut recv: Receiver<Event>, model: Arc<Mutex<Model>>) -> Self {
        let this = Self {
            view: view.clone(),
            main: MainPresenter::new(&view.main_page, model),
        };
        glib::spawn_future_local(glib::clone!(
            #[weak(rename_to = main)]
            this.main,
            async move {
                while let Some(event) = recv.recv().await {
                    main.borrow().process_event(&event);
                    #[allow(clippy::single_match)]
                    match event {
                        Event::Error(e) => {
                            view.error(e);
                        }
                        _ => {}
                    }
                }
            }
        ));
        this.view.window.present();
        this
    }
}
