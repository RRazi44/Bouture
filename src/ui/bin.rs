//! Envoi d'un fichier à la corbeille.
use std::path::Path;

#[cfg(windows)]
pub fn send(path: &Path) -> Result<(), String> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::UI::Shell::{
        FO_DELETE, FOF_ALLOWUNDO, FOF_NOCONFIRMATION, FOF_NOERRORUI, FOF_SILENT, FOF_WANTNUKEWARNING, SHFILEOPSTRUCTW,
        SHFileOperationW,
    };

    if !path.is_absolute() {
        return Err("Son chemin est incomplet.".into());
    }
    // Windows attend une liste de chemins terminée par deux zéros.
    let from: Vec<u16> = path.as_os_str().encode_wide().chain([0, 0]).collect();
    let mut op = SHFILEOPSTRUCTW {
        hwnd: std::ptr::null_mut(),
        wFunc: FO_DELETE,
        pFrom: from.as_ptr(),
        pTo: std::ptr::null(),
        // NUKEWARNING : Windows demande confirmation si la corbeille ne peut pas recevoir le fichier.
        fFlags: (FOF_ALLOWUNDO | FOF_NOCONFIRMATION | FOF_WANTNUKEWARNING | FOF_SILENT | FOF_NOERRORUI) as u16,
        fAnyOperationsAborted: 0,
        hNameMappings: std::ptr::null_mut(),
        lpszProgressTitle: std::ptr::null(),
    };
    // SAFETY: `op` et `from` vivent pendant tout l'appel, et `from` finit par deux zéros.
    let code = unsafe { SHFileOperationW(&mut op) };
    if op.fAnyOperationsAborted != 0 {
        return Err("Vous avez annulé.".into());
    }
    if code != 0 || path.exists() {
        return Err(format!("Il est peut-être ouvert dans un autre logiciel (code {code:#x})."));
    }
    Ok(())
}

#[cfg(not(windows))]
pub fn send(path: &Path) -> Result<(), String> {
    trash::delete(path).map_err(|e| e.to_string())
}
