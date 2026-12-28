use hidapi::{HidApi, HidDevice};

/// Procura e abre coleções HID de um modelo específico.
#[derive(Default)]
pub struct Finder {
    /// Reaproveitado entre buscas: criar um contexto varre todos os dispositivos do computador.
    api: Option<HidApi>,
}

impl Finder {
    /// `Ok(None)` = o aparelho não está conectado.
    pub fn open(&mut self, vid: u16, pid: u16, usage_page: u16, usage: u16) -> Result<Option<HidDevice>, String> {
        let api = match &mut self.api {
            Some(api) => api,
            none => none.insert(HidApi::new().map_err(|e| e.to_string())?),
        };
        // Sem limpar a lista, sobrariam aparelhos de outras marcas da varredura inicial.
        api.reset_devices().and_then(|()| api.add_devices(vid, pid)).map_err(|e| e.to_string())?;
        let info = api.device_list().find(|d| {
            (d.vendor_id(), d.product_id(), d.usage_page(), d.usage()) == (vid, pid, usage_page, usage)
        });
        info.map(|d| d.open_device(api).map_err(|e| format!("Não foi possível abrir o aparelho: {e}"))).transpose()
    }
}

/// Diz se o aparelho aberto continua conectado.
///
/// Com os drivers da Logitech, uma leitura pendente não falha quando o cabo é retirado:
/// ela só para de receber dados. Por isso é preciso perguntar ao Windows.
#[cfg(windows)]
pub fn is_present(device: &HidDevice) -> bool {
    device.get_device_info().map_or(true, |info| path_exists(&info.path().to_string_lossy()))
}

#[cfg(windows)]
fn path_exists(path: &str) -> bool {
    use std::os::windows::fs::OpenOptionsExt;
    // Acesso 0 só consulta: não disputa o aparelho com o jogo.
    let opened = std::fs::OpenOptions::new().access_mode(0).share_mode(3).open(path);
    // Qualquer outro erro (acesso negado, por exemplo) ainda significa que ele existe.
    !matches!(opened, Err(e) if e.kind() == std::io::ErrorKind::NotFound)
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    #[test]
    fn tells_connected_from_removed() {
        let api = HidApi::new().unwrap();
        let Some(real) = api.device_list().next() else { return };
        let path = real.path().to_string_lossy().into_owned();
        assert!(path_exists(&path));
        assert!(!path_exists(&path.to_lowercase().replacen("vid_", "vid_0", 1).replace("&col", "&cox")));
    }
}
