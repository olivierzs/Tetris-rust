use beryllium::*;

mod window;

fn main() {
    let sdl = Sdl::init(init::InitFlags::EVERYTHING);

    sdl.set_gl_context_major_version(3).unwrap();
    sdl.set_gl_context_minor_version(3).unwrap();
    sdl.set_gl_profile(video::GlProfile::Core).unwrap();
    #[cfg(target_os = "macos")]
    {
        sdl
        .set_gl_context_flags(video::GlContextFlags::FORWARD_COMPATIBLE)
        .unwrap();
    }


    let _win = window::create_window(&sdl);

    'main_loop: loop {
    // handle events this frame
    while let Some(event) = sdl.poll_events() {
        match event {
            (events::Event::Quit, _) => break 'main_loop,
            _ => (),
        }
        // unsafe {
        // load_gl_with(|f_name| win.get_proc_address(f_name));
        // }

        // unsafe {
        // glClearColor(0.2, 0.3, 0.3, 1.0);
        // }
    }

    // here's where we could change the world state and draw.
  }
}
