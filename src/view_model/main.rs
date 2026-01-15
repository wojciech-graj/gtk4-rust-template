use glib::{object::ObjectExt, BindingFlags};

use crate::view::main::MainView;

mod imp {
    use std::cell::RefCell;

    use glib::{
        prelude::ObjectExt,
        subclass::{object::ObjectImpl, prelude::DerivedObjectProperties, types::ObjectSubclass},
        Properties,
    };

    #[derive(Properties, Default)]
    #[properties(wrapper_type = super::MainViewModel)]
    pub struct MainViewModel {
        #[property(get, set)]
        pub duration: RefCell<u64>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for MainViewModel {
        const NAME: &'static str = "MainViewModel";
        type Type = super::MainViewModel;

        fn new() -> Self {
            Self::default()
        }
    }

    #[glib::derived_properties]
    impl ObjectImpl for MainViewModel {}
}

glib::wrapper! {
    pub struct MainViewModel(ObjectSubclass<imp::MainViewModel>);
}

impl MainViewModel {
    pub fn new(view: &MainView) -> Self {
        let this: Self = glib::Object::builder().build();

        this.bind_property("duration", &view.duration, "value")
            .flags(BindingFlags::SYNC_CREATE | BindingFlags::BIDIRECTIONAL)
            .build();

        this
    }
}
