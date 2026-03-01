use tao::event_loop::{ControlFlow, EventLoopBuilder};
use tray_icon::{
    menu::{Menu, MenuItem, MenuEvent},
    TrayIconBuilder,
};
use std::process::Command;

fn load_icon(path: &std::path::Path) -> tray_icon::Icon {
    let (icon_rgba, icon_width, icon_height) = {
        let image = image::open(path)
            .expect("Errore: Assicurati di aver messo un file 'icon.png' nella cartella fiber_tray!")
            .into_rgba8();
        let (width, height) = image.dimensions();
        let rgba = image.into_raw();
        (rgba, width, height)
    };
    tray_icon::Icon::from_rgba(icon_rgba, icon_width, icon_height).expect("Errore formato icona")
}

fn main() {
    // 1. Il motore che tiene il programma in vita in modo invisibile
    let event_loop = EventLoopBuilder::new().build();

    // 2. Creiamo il menu (Tasto destro sull'icona)
    let tray_menu = Menu::new();
    let open_i = MenuItem::new("Apri Fiber Guard", true, None);
    let quit_i = MenuItem::new("Esci", true, None);
    let _ = tray_menu.append(&open_i);
    let _ = tray_menu.append(&quit_i);

    // 3. Carichiamo l'icona con il PERCORSO ASSOLUTO CORRETTO
    let icon_path = std::path::Path::new("/home/biacca/fiber_tray/icon.png");
    let icon = load_icon(icon_path);

    // 4. Creiamo la Tray Icon vera e propria vicino all'orologio
    let _tray_icon = TrayIconBuilder::new()
        .with_menu(Box::new(tray_menu))
        .with_tooltip("Fiber Guard - Avviatore Rapido")
        .with_icon(icon)
        .build()
        .unwrap();

    let menu_channel = MenuEvent::receiver();

    // 5. Loop infinito che ascolta i tuoi click
    event_loop.run(move |_event, _, control_flow| {
        *control_flow = ControlFlow::Wait;

        if let Ok(event) = menu_channel.try_recv() {
            if event.id == open_i.id() {
                // Lanciamo il vero antivirus aprendo un terminale che chiede la password sudo
                Command::new("x-terminal-emulator")
                    .arg("-e")
                    .arg("sudo /home/biacca/antivirus-sviluppo/target/debug/fiber_guard_core")
                    .spawn()
                    .expect("Errore nell'apertura del programma");
            } else if event.id == quit_i.id() {
                // Esce dal programmino dell'icona
                *control_flow = ControlFlow::Exit;
            }
        }
    });
}
