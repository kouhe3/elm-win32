use std::ffi::OsString;
use std::os::windows::ffi::OsStringExt;
use std::path::PathBuf;
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::Controls::Dialogs::*;
use windows::core::{HSTRING, PCWSTR, PWSTR};

pub(crate) fn encode_filters(filters: &[(&str, &str)]) -> Vec<u16> {
    let mut encoded = Vec::new();
    for &(label, pattern) in filters {
        for field in [label, pattern] {
            assert!(
                !field.is_empty() && !field.contains('\0'),
                "invalid file filter"
            );
            encoded.extend(field.encode_utf16());
            encoded.push(0);
        }
    }
    encoded.push(0);
    encoded
}

pub(crate) fn open_file(owner: HWND, title: &str, filters: &[u16]) -> Result<Option<PathBuf>, u32> {
    select_file(
        owner,
        title,
        filters,
        &mut vec![0; 32_768],
        PCWSTR::null(),
        false,
    )
}

pub(crate) fn save_file(owner: HWND, title: &str, filters: &[u16]) -> Result<Option<PathBuf>, u32> {
    select_file(
        owner,
        title,
        filters,
        &mut vec![0; 32_768],
        PCWSTR::null(),
        true,
    )
}

fn select_file(
    owner: HWND,
    title: &str,
    filters: &[u16],
    path: &mut [u16],
    directory: PCWSTR,
    save: bool,
) -> Result<Option<PathBuf>, u32> {
    let title = HSTRING::from(title);
    let mut dialog = OPENFILENAMEW {
        lStructSize: size_of::<OPENFILENAMEW>() as u32,
        hwndOwner: owner,
        lpstrFilter: if filters.len() == 1 {
            PCWSTR::null()
        } else {
            PCWSTR(filters.as_ptr())
        },
        nFilterIndex: 1,
        lpstrFile: PWSTR(path.as_mut_ptr()),
        nMaxFile: path.len() as u32,
        lpstrInitialDir: directory,
        lpstrTitle: PCWSTR(title.as_ptr()),
        Flags: OFN_EXPLORER
            | OFN_NOCHANGEDIR
            | if save {
                OFN_PATHMUSTEXIST | OFN_OVERWRITEPROMPT
            } else {
                OFN_FILEMUSTEXIST
            },
        ..Default::default()
    };
    let selected = unsafe {
        if save {
            GetSaveFileNameW(&mut dialog)
        } else {
            GetOpenFileNameW(&mut dialog)
        }
    };
    if selected.as_bool() {
        let end = path
            .iter()
            .position(|&unit| unit == 0)
            .expect("file path terminator");
        return Ok(Some(OsString::from_wide(&path[..end]).into()));
    }
    match unsafe { CommDlgExtendedError() }.0 {
        0 => Ok(None),
        code => Err(code),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::Foundation::{LPARAM, WPARAM};
    use windows::Win32::UI::WindowsAndMessaging::*;
    use windows::core::w;

    #[test]
    #[ignore = "opens native file dialogs; run in an interactive Windows session"]
    fn native_file_picker_selects_unicode_path_and_cancels() {
        use std::os::windows::ffi::OsStrExt;

        const TITLE: &str = "elm-win32 file picker regression";
        const CANCEL_TITLE: &str = "elm-win32 file picker cancel regression";
        std::thread_local! {
            static BUTTON: std::cell::Cell<i32> = const { std::cell::Cell::new(IDOK.0) };
        }

        unsafe extern "system" fn dismiss(_: HWND, _: u32, timer: usize, _: u32) {
            let id = BUTTON.get();
            let title = if id == IDOK.0 { TITLE } else { CANCEL_TITLE };
            let Ok(dialog) = (unsafe { FindWindowW(w!("#32770"), &HSTRING::from(title)) }) else {
                return;
            };
            unsafe {
                let _ = KillTimer(None, timer);
                if id == IDCANCEL.0 {
                    let _ = PostMessageW(Some(dialog), WM_CLOSE, WPARAM(0), LPARAM(0));
                } else if let Ok(button) = GetDlgItem(Some(dialog), id) {
                    let _ = PostMessageW(Some(button), BM_CLICK, WPARAM(0), LPARAM(0));
                }
            }
        }

        let path = std::env::temp_dir().join(format!("elm-win32-选择-{}.txt", std::process::id()));
        std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
            .unwrap();
        let mut buffer = vec![0; 32_768];
        for (out, unit) in buffer
            .iter_mut()
            .zip(path.file_name().unwrap().encode_wide())
        {
            *out = unit;
        }
        let filters = encode_filters(&[("文本", "*.txt;*.log"), ("All", "*.*")]);
        assert_ne!(unsafe { SetTimer(None, 0, 500, Some(dismiss)) }, 0);
        let directory: Vec<_> = path
            .parent()
            .unwrap()
            .as_os_str()
            .encode_wide()
            .chain([0])
            .collect();
        let selected = select_file(
            HWND::default(),
            TITLE,
            &filters,
            &mut buffer,
            PCWSTR(directory.as_ptr()),
            false,
        );
        std::fs::remove_file(&path).unwrap();
        assert_eq!(selected, Ok(Some(path)));

        BUTTON.set(IDCANCEL.0);
        assert_ne!(unsafe { SetTimer(None, 0, 500, Some(dismiss)) }, 0);
        assert_eq!(
            open_file(HWND::default(), CANCEL_TITLE, &encode_filters(&[])),
            Ok(None)
        );
    }
}
