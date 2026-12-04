use beryllium::*;

pub fn create_window(sdl: &Sdl) -> video::GlWindow {
    
        let win_args = video::CreateWinArgs {
        title: "Tetris",
        width: 800,
        height: 600,
        allow_high_dpi: true,
        borderless: false,
        resizable: false,
    };

    let win = sdl
        .create_gl_window(win_args)
        .expect("couldn't make a window and context");

    println!("fenêtre créée");
    win
}
