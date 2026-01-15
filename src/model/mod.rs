use std::time::Duration;

use anyhow::{Error, Result, bail};
use log::error;
use tokio::sync::mpsc;

#[derive(Debug)]
#[non_exhaustive]
pub enum Event {
    Error(Error),
    Slept,
}

#[derive(Clone, Debug)]
pub struct Model {
    pub send: mpsc::Sender<Event>,
}

impl Model {
    pub const fn new(send: mpsc::Sender<Event>) -> Self {
        Self { send }
    }

    #[allow(clippy::needless_pass_by_ref_mut)]
    pub async fn sleep(&mut self, duration: Duration) -> Result<()> {
        if duration.as_secs() >= 3 {
            error!("Duration too long");
            bail!("Duration too long");
        }
        tokio::time::sleep(duration).await;
        self.send.send(Event::Slept).await?;
        Ok(())
    }
}

/// Spawn a fallible task that uses the model on the tokio runtime with error propagation
macro_rules! spawn {
    ($model:expr, $f:expr) => {
        #[allow(clippy::significant_drop_tightening)] 
        $crate::runtime().spawn(glib::clone!(
            #[strong(rename_to = model)]
            $model,
            async move {
                let mut model = model.lock().await;
                let Err(e) = ($f)(&mut model).await else {
                    return;
                };
                model.send.send(Event::Error(e)).await.unwrap();
            }
        ));
    };
}
pub(crate) use spawn;
