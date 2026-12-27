use std::ptr::{from_mut, from_ref};

use windows::core::{BOOL, s};
use windows::Win32::Foundation::{COLORREF, HINSTANCE, HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{ANTIALIASED_QUALITY, BeginPaint, CLIP_DEFAULT_PRECIS, CreateFontIndirectA,
  CreateSolidBrush, DEFAULT_PITCH, DT_CENTER, DT_SINGLELINE, DT_VCENTER, DrawTextA, EndPaint, FF_MODERN, FW_NORMAL,
  LOGFONTA, OEM_CHARSET, OUT_DEVICE_PRECIS, PAINTSTRUCT, SelectObject, UpdateWindow};
use windows::Win32::UI::HiDpi::{PROCESS_PER_MONITOR_DPI_AWARE, SetProcessDpiAwareness};
use windows::Win32::UI::WindowsAndMessaging::{
  CS_HREDRAW, CS_VREDRAW, CreateWindowExA, DefWindowProcA, DispatchMessageA, GetClientRect,
  GetMessageA, IDC_ARROW, IDI_APPLICATION, LoadCursorW, LoadIconW, PostQuitMessage, RegisterClassExA, SW_SHOWDEFAULT,
  ShowWindow, TranslateMessage, WM_DESTROY, WM_PAINT, WNDCLASSEXA, WS_EX_OVERLAPPEDWINDOW, WS_OVERLAPPEDWINDOW};

#[allow(non_snake_case, unused_must_use)]
fn main() {
  let szClassName = s!("HelloRust");
  let szWindowName = s!("Hello Rust");

  unsafe {
    let instance = HINSTANCE::default();

    let wndClass = WNDCLASSEXA{
      cbSize: size_of::<WNDCLASSEXA>() as _, // getting the size of a struct, according to the sample
      style: CS_VREDRAW | CS_HREDRAW,
      hInstance: instance,
      cbClsExtra: 0,
      cbWndExtra: 0,
      hIcon: LoadIconW(None, IDI_APPLICATION).unwrap(),
      hCursor: LoadCursorW(None, IDC_ARROW).unwrap(),
      lpfnWndProc: Some(win_proc),
      lpszClassName: szClassName,
      lpszMenuName: s!(""),
      hIconSm: LoadIconW(None, IDI_APPLICATION).unwrap(),
      hbrBackground: CreateSolidBrush(COLORREF(0x00FFFFFF))
    };

    RegisterClassExA(std::ptr::from_ref(&wndClass));

    let hWindowResult = CreateWindowExA(
      WS_EX_OVERLAPPEDWINDOW,
      szClassName,
      szWindowName,
      WS_OVERLAPPEDWINDOW,
      200, // x
      200, // y
      600, // width
      500, // height
      None,
      None,
      Some(instance),
      None
    );

    if hWindowResult.is_err() {
      panic!("An error occurred while creating the window {}", hWindowResult.err().unwrap());
    }

    let hWindow = hWindowResult.unwrap();

    ShowWindow(hWindow, SW_SHOWDEFAULT);
    UpdateWindow(hWindow);

    SetProcessDpiAwareness(PROCESS_PER_MONITOR_DPI_AWARE);

    let mut msg = std::mem::zeroed();

    // letting msg inferred as mutable pointer would've work, but that's a problem for Windows (invalid pointer read from GetMessageA)
    // according to the sample, msg must be zeroed and mutable, and it may only pass to the GetMessageA as mutable reference
    while GetMessageA(&mut msg, None, 0, 0) != BOOL(0) {
      let _ = TranslateMessage(from_ref(&msg));
      DispatchMessageA(from_ref(&msg));
    }
  }
}

// it needs to be indicated as extern "system" according to the sample
#[allow(non_snake_case, unused_must_use)]
extern "system" fn win_proc(hwnd: HWND, msg: u32, wParam: WPARAM, lParam: LPARAM) -> LRESULT {
  unsafe {
    let hdc;
    let mut paintstruct = PAINTSTRUCT::default();
    let mut rect = RECT::default();

    let logFont = LOGFONTA{
      lfHeight: 50,
      lfWidth: 0,
      lfEscapement: 0,
      lfOrientation: 0,
      lfWeight: FW_NORMAL.0.cast_signed(),
      lfItalic: 0,
      lfUnderline: 0,
      lfStrikeOut: 0,
      lfCharSet: OEM_CHARSET,
      lfOutPrecision: OUT_DEVICE_PRECIS,
      lfClipPrecision: CLIP_DEFAULT_PRECIS,
      lfPitchAndFamily: DEFAULT_PITCH.0 | FF_MODERN.0,
      lfQuality: ANTIALIASED_QUALITY,
      lfFaceName: to_i8_array(String::from("Segoe UI"))
    };

    let font = CreateFontIndirectA(from_ref(&logFont));

    return match msg {
      WM_PAINT => {
        hdc = BeginPaint(hwnd, from_mut(&mut paintstruct));

        // deceptive going on here, the way this function returns an error
        // it returns invalid window handle when in fact it's not (it's the rect variable)
        // almost the exact problem as from the msg variable
        GetClientRect(hwnd, from_mut(&mut rect));
        SelectObject(hdc, font.into());

        let mut text = String::from("Hello, Windows!");
        DrawTextA(hdc, text.as_bytes_mut(), from_mut(&mut rect), DT_SINGLELINE | DT_CENTER | DT_VCENTER);
        EndPaint(hwnd, from_mut(&mut paintstruct));

        LRESULT(0)
      },
      WM_DESTROY => {
        PostQuitMessage(0);
        LRESULT(0)
      },
      _ => DefWindowProcA(hwnd, msg, wParam, lParam)
    }
  }
}

fn to_i8_array(face_name: String) -> [i8; 32] {
  let char_array = face_name.as_bytes();
  let len = char_array.len();

  if len > 32 {
    panic!("Face name length exceeded more than 32 characters");
  }

  let mut arr: [i8; 32] = std::array::repeat(0);

  for i in 0..len {
    arr[i] = char_array[i].cast_signed();
  }

  return arr;
}
