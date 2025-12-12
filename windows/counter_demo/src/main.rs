#![windows_subsystem = "windows"]   // no console window

use std::sync::mpsc::{channel, Receiver, Sender};
use std::thread;
use std::time::Duration;
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::LibraryLoader::*;
use windows::Win32::UI::WindowsAndMessaging::*;

// ---------- STATE ----------

#[derive(Clone, Debug)]
struct State {
    count: i32,
}

impl State {
    fn new() -> Self {
        Self { count: 0 }
    }
}

// ---------- MESSAGES ----------

#[derive(Debug, Clone)]
enum Msg {
    Increment,
    Reset,
}

// ---------- REDUCER ----------

fn update(state: &State, msg: &Msg) -> State {
    match msg {
        Msg::Increment => State {
            count: state.count + 1,
        },
        Msg::Reset => State {
            count: 0,
        },
    }
}

// ---------- RENDER ----------

fn render(hwnd: HWND, state: &State) {
    unsafe {
        let text = format!("Count: {}", state.count);
        let wide: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();
        if let Ok(label) = GetDlgItem(hwnd, 1000) {
            let _ = SetWindowTextW(label, PCWSTR(wide.as_ptr()));
        }
    }
}

// ---------- APP CONTEXT ----------

struct App {
    state: State,
    tx: Sender<Msg>,
}

std::thread_local! {
    static APP: std::cell::RefCell<Option<App>> = std::cell::RefCell::new(None);
}

fn dispatch(msg: Msg) {
    APP.with(|app| {
        if let Some(app) = app.borrow().as_ref() {
            let _ = app.tx.send(msg);
        }
    });
}

// ---------- WINDOW PROC ----------

unsafe extern "system" fn wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_CREATE => {
            let hinst = GetModuleHandleW(None).unwrap();

            // label
            CreateWindowExW(
                Default::default(),
                w!("STATIC"),
                w!("Count: 0"),
                WS_CHILD | WS_VISIBLE,
                20,
                20,
                150,
                25,
                hwnd,
                HMENU(1000),
                hinst,
                None,
            );

            // increment button
            CreateWindowExW(
                Default::default(),
                w!("BUTTON"),
                w!("Increment"),
                WS_CHILD | WS_VISIBLE,
                20,
                60,
                100,
                30,
                hwnd,
                HMENU(101),
                hinst,
                None,
            );

            // reset button
            CreateWindowExW(
                Default::default(),
                w!("BUTTON"),
                w!("Reset"),
                WS_CHILD | WS_VISIBLE,
                130,
                60,
                100,
                30,
                hwnd,
                HMENU(102),
                hinst,
                None,
            );

            LRESULT(0)
        }

        WM_COMMAND => {
            match LOWORD(wparam.0 as u32) {
                101 => dispatch(Msg::Increment),
                102 => dispatch(Msg::Reset),
                _ => {}
            }
            LRESULT(0)
        }

        WM_DESTROY => {
            PostQuitMessage(0);
            LRESULT(0)
        }

        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

// ---------- MAIN ----------

fn main() -> Result<()> {
    unsafe {
        let hinst = GetModuleHandleW(None).unwrap();

        let wnd_class = WNDCLASSW {
            lpfnWndProc: Some(wnd_proc),
            hInstance: hinst.into(),
            lpszClassName: w!("CounterWindowClass"),
            hCursor: LoadCursorW(None, IDC_ARROW)?,
            hbrBackground: HBRUSH((COLOR_BTNFACE.0 + 1) as isize),
            ..Default::default()
        };

        RegisterClassW(&wnd_class);

        let hwnd = CreateWindowExW(
            Default::default(),
            w!("CounterWindowClass"),
            w!("Counter – Reactive Rust"),
            WS_OVERLAPPEDWINDOW & !WS_MAXIMIZEBOX,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            260,
            150,
            None,
            None,
            hinst,
            None,
        )?;

        // reactive setup
        let (tx, rx) = channel::<Msg>();
        APP.with(|app| {
            *app.borrow_mut() = Some(App {
                state: State::new(),
                tx,
            });
        });

        ShowWindow(hwnd, SW_SHOW);

        // message loop
        let mut msg = MSG::default();
        loop {
            if PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).into() {
                if msg.message == WM_QUIT {
                    break;
                }
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }

            // process app messages
            while let Ok(m) = rx.try_recv() {
                APP.with(|app| {
                    if let Some(app) = app.borrow_mut().as_mut() {
                        let new_state = update(&app.state, &m);
                        app.state = new_state.clone();
                        render(hwnd, &new_state);
                    }
                });
            }

            thread::sleep(Duration::from_millis(10)); // tame CPU
        }

        Ok(())
    }
}
