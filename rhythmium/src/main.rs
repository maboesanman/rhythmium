#![allow(clippy::new_ret_no_self)]

use std::{process::exit, thread};

use cef_app::RhythmiumCefApp;
use cef_rust::functions::initialize::initialize_from_env;
use scene::{
    image_view::{ImageFit, ImageViewBuilder},
    scene_view::SceneViewBuilder,
    view::ActiveView,
    web_view::WebViewBuilder,
};
use taffy::prelude::*;
use winit::event_loop::EventLoop;

pub mod cef_app;
pub mod scene;

pub fn main() {
    env_logger::init();

    // the winit event loop needs to launch first.
    // in particular, it needs to run before the cef subprocess is launched.
    let event_loop = EventLoop::<RhythmiumEvent>::with_user_event()
        .build()
        .unwrap();

    let proxy = event_loop.create_proxy();
    let other_proxy = proxy.clone();

    // this sends a "DoCefWorkNow" event every 10ms to the event loop.
    thread::spawn(move || {
        loop {
            other_proxy
                .send_event(RhythmiumEvent::DoCefWorkNow)
                .unwrap();
            thread::sleep(std::time::Duration::from_millis(10));
        }
    });

    let paths = cef_app::Paths::new().unwrap();

    println!("{paths:?}");

    let settings = cef_app::get_settings(&paths);

    println!("{settings:#?}");

    if let Err(e) = initialize_from_env(settings, || RhythmiumCefApp::new(proxy)) {
        exit(e);
    }

    let mut taffy = TaffyTree::new();

    let front = taffy
        .new_leaf(Style {
            grid_row: line(1),
            grid_column: line(1),
            ..Default::default()
        })
        .unwrap();

    let back = taffy
        .new_leaf(Style {
            grid_row: line(1),
            grid_column: line(1),
            margin: Rect {
                top: length(16.0f32),
                bottom: length(16.0f32),
                left: length(16.0f32),
                right: length(16.0f32),
            },
            ..Default::default()
        })
        .unwrap();

    let root = taffy
        .new_with_children(
            Style {
                display: Display::Grid,
                grid_template_columns: vec![fr(1.0f32)],
                grid_template_rows: vec![fr(1.0f32)],
                size: Size {
                    width: percent(1.0f32),
                    height: percent(1.0f32),
                },
                ..Default::default()
            },
            &[back, front],
        )
        .unwrap();

    let scene = scene::Scene {
        root,
        view_tree: taffy,
    };

    let mut view_builder = SceneViewBuilder::new(scene);

    view_builder.add_view(back, Box::new(WebViewBuilder::new()));

    view_builder.add_view(
        front,
        Box::new(ImageViewBuilder::new(
            include_bytes!("../assets/pointing.png"),
            ImageFit::SetWidth(scene::image_view::ImageJustification::End),
        )),
    );

    let mut active_view = ActiveView::new(WebViewBuilder::new());

    event_loop.run_app(&mut active_view).unwrap();

    // scene::view::run(event_loop, Box::new(view_builder));
}

#[derive(Debug, Clone)]
pub enum RhythmiumEvent {
    RenderFrame,
    DoCefWorkNow,
    DoCefWorkLater(u64),
}
