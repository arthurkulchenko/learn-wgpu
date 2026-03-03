use tracing::{error, info, warn};
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::*;
use wgpu::{include_wgsl, util::DeviceExt};
use winit::{event::*,event_loop::{ControlFlow, EventLoop},window::{Window, WindowBuilder}};
use cgmath::prelude::*;
// use cgmath::InnerSpace;
use crate::state::State;

mod misc;
mod texture;
mod controller;
mod state;

#[rustfmt::skip]
pub const OPENGL_TO_WGPU_MATRIX: cgmath::Matrix4<f32> = cgmath::Matrix4::new(
    1.0, 0.0, 0.0, 0.0,
    0.0, 1.0, 0.0, 0.0,
    0.0, 0.0, 0.5, 0.0,
    0.0, 0.0, 0.5, 1.0,
);

pub struct Camera {
    pub eye: cgmath::Point3<f32>,
    pub target: cgmath::Point3<f32>,
    pub up: cgmath::Vector3<f32>,
    pub aspect: f32,
    pub fovy: f32,
    pub znear: f32,
    pub zfar: f32,
}

impl Camera {
    fn build_view_projection_matrix(&self) -> cgmath::Matrix4<f32> {
        // 1.
        let view = cgmath::Matrix4::look_at_rh(self.eye, self.target, self.up);
        // 2.
        let proj = cgmath::perspective(cgmath::Deg(self.fovy), self.aspect, self.znear, self.zfar);

        // 3.
        return OPENGL_TO_WGPU_MATRIX * proj * view;
    }
}

// We need this for Rust to store our data correctly for the shaders
#[repr(C)]
// This is so we can store this in a buffer
#[derive(Debug, Copy, Clone, bytemuck::Pod, bytemuck::Zeroable)]
pub struct CameraUniform {
    // We can't use cgmath with bytemuck directly so we'll have
    // to convert the Matrix4 into a 4x4 f32 array
    pub view_proj: [[f32; 4]; 4],
}

impl CameraUniform {
    fn new() -> Self {
        // use cgmath::SquareMatrix;
        Self { view_proj: cgmath::Matrix4::identity().into(), }
    }

    fn update_view_proj(&mut self, camera: &Camera) {
        self.view_proj = camera.build_view_projection_matrix().into();
    }
}

#[cfg_attr(target_arch = "wasm32", wasm_bindgen(start))]
pub async fn run() {
    cfg_if::cfg_if! {
        if #[cfg(target_arch = "wasm32")] {
            console_error_panic_hook::set_once();
            tracing_wasm::set_as_global_default();
        } else {
            tracing_subscriber::fmt::init()
        }
    }
    // info!("info!!!");
    // warn!("warning");
    // error!("eeeeeek");
    let event_loop = EventLoop::new();
    let window = WindowBuilder::new().build(&event_loop).unwrap();

    web_wasm(&window);

    let mut state = State::new(&window).await;

    event_loop.run(move |event, _, control_flow| match event {
        // Event::WindowEvent { ref event, window_id, } if window_id == winit_window.id() => match event {
        Event::WindowEvent { ref event, window_id, } if window_id == window.id() => if !state.input(event) {
        // Event::WindowEvent { ref event, window_id, } if window_id == window.id() => if true {
            match event {
                WindowEvent::CloseRequested | WindowEvent::KeyboardInput { input: KeyboardInput { state: ElementState::Pressed, virtual_keycode: Some(VirtualKeyCode::Escape), .. }, .. } => *control_flow = ControlFlow::Exit,
                // NOTICE: Crash with Caused by:
                //                              In Device::create_texture
                //                                note: label = `depth_texture`
                //                              Dimension X value 4294967295 exceeds the limit of 8192
                // WindowEvent::Resized(physical_size) => {
                //     // state.config.width = physical_size.width / 2;
                //     // state.config.height = physical_size.height / 2;
                //     // &state.device, &state.config
                //     state.resize(*physical_size);
                // }
                WindowEvent::ScaleFactorChanged { new_inner_size, .. } => { state.resize(**new_inner_size); } // new_inner_size is &&mut so we have to dereference it twice
                _ => {}
            }
        },
        Event::RedrawRequested(window_id) if window_id == window.id() => {
            state.update();
            match state.render() {
                Ok(_) => {}
                // Reconfigure the surface if lost
                // Err(wgpu::SurfaceError::Lost) => state.resize(state.size),
                // The system is out of memory, we should probably quit
                Err(wgpu::SurfaceError::OutOfMemory) => *control_flow = ControlFlow::Exit,
                // All other errors (Outdated, Timeout) should be resolved by the next frame
                Err(e) => eprintln!("{:?}", e),
            }
        },
        // RedrawRequested will only trigger once, unless we manually request it.
        Event::MainEventsCleared => { window.request_redraw(); },
        _ => {}
    });
}


fn web_wasm(window: &Window) {
    #[cfg(target_arch = "wasm32")]
    {
        // Winit prevents sizing with CSS, so we have to
        // set the size manually when on web.
        use winit::dpi::PhysicalSize;
        window.set_inner_size(PhysicalSize::new(450, 400));

        use winit::platform::web::WindowExtWebSys;
        web_sys::window().and_then(|win| win.document()).and_then(|doc| {
            let dst = doc.get_element_by_id("wasm-example")?;
            let canvas = web_sys::Element::from(window.canvas());
            dst.append_child(&canvas).ok()?;
            Some(())
        }).expect("Couldn't append canvas to div.");
    }
}
