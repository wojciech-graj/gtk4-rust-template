use std::{cell::RefCell, rc::Rc, sync::Arc, time::Duration};

use tokio::sync::Mutex;

use crate::{
    model::{self, Event, Model},
    view::main::MainView,
    view_model::main::MainViewModel,
};

#[derive(Clone, Debug)]
pub struct MainPresenter {
    view_model: MainViewModel,
    view: MainView,
    model: Arc<Mutex<Model>>,
}

impl MainPresenter {
    pub fn new(view: &MainView, model: Arc<Mutex<Model>>) -> Rc<RefCell<Self>> {
        let this = Rc::new(RefCell::new(Self {
            view_model: MainViewModel::new(&view),
            view: view.clone(),
            model,
        }));

        view.connect_signals(&this);

        this
    }

    pub fn process_event(&self, event: &Event) {
        #[allow(clippy::single_match)]
        match event {
            Event::Slept => {
                self.view.success();
            }
            _ => {}
        }
    }

    pub fn on_sleep_clicked(&self) {
        let duration = Duration::from_secs(self.view_model.duration());
        model::spawn!(self.model, async move |model: &mut Model| model.sleep(duration).await);
    }
}
