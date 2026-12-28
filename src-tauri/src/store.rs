use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use wheel_core::config::Config;

pub struct Store {
    path: PathBuf,
    /// O arquivo existente não pôde ser lido nem copiado; não pode ser sobrescrito sem cópia.
    unsaved_original: AtomicBool,
}

impl Store {
    pub fn new(dir: &Path) -> Self {
        Self { path: dir.join("config.json"), unsaved_original: AtomicBool::new(false) }
    }

    /// Lê a configuração. Se estiver danificada, guarda uma cópia e avisa.
    pub fn load(&self) -> (Config, Option<String>) {
        let text = match std::fs::read_to_string(&self.path) {
            Ok(text) => text,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return (Config::default(), None),
            Err(e) => return self.set_aside(e.to_string()),
        };
        let parsed = serde_json::from_str::<Config>(&text).map_err(|e| e.to_string());
        match parsed.and_then(|c| check(&c).map(|()| c)) {
            Ok(config) => (config, None),
            Err(e) => self.set_aside(e),
        }
    }

    fn set_aside(&self, why: String) -> (Config, Option<String>) {
        let notice = match self.back_up() {
            Ok(backup) => format!("Não foi possível ler seus perfis ({why}). Há uma cópia em {}.", backup.display()),
            Err(e) => {
                self.unsaved_original.store(true, Ordering::Relaxed);
                format!("Não foi possível ler seus perfis ({why}) nem copiar o arquivo ({e}). Reinicie o app para tentar de novo.")
            }
        };
        (Config::default(), Some(notice))
    }

    fn back_up(&self) -> std::io::Result<PathBuf> {
        let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
        let backup = self.path.with_file_name(format!("config.danificado-{stamp}.json"));
        std::fs::copy(&self.path, &backup).map(|_| backup)
    }

    /// Grava em arquivo temporário e troca, para nunca deixar um arquivo pela metade.
    pub fn save(&self, config: &Config) -> Result<(), String> {
        let write = || -> std::io::Result<()> {
            std::fs::create_dir_all(self.path.parent().unwrap())?;
            if self.unsaved_original.load(Ordering::Relaxed) {
                self.back_up()?;
                self.unsaved_original.store(false, Ordering::Relaxed);
            }
            let temp = self.path.with_extension("tmp");
            std::fs::write(&temp, serde_json::to_vec_pretty(config)?)?;
            std::fs::rename(&temp, &self.path)
        };
        write().map_err(|e| format!("não foi possível salvar: {e}"))
    }
}

pub fn check(config: &Config) -> Result<(), String> {
    config.validate(|key| crate::keys::scan_code(key).is_some())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn never_overwrites_a_file_it_could_not_read_or_copy() {
        use std::os::windows::fs::OpenOptionsExt;
        let dir = std::env::temp_dir().join(format!("wheel-app-lock-{}", std::process::id()));
        let store = Store::new(&dir);
        let mut original = Config::default();
        original.profiles[0].name = "Original".into();
        store.save(&original).unwrap();

        let locked = std::fs::OpenOptions::new().read(true).share_mode(0).open(dir.join("config.json")).unwrap();
        assert!(store.load().1.is_some());
        assert!(store.save(&Config::default()).is_err());
        drop(locked);
        store.save(&Config::default()).unwrap();
        let kept = std::fs::read_dir(&dir).unwrap().any(|f| {
            std::fs::read_to_string(f.unwrap().path()).unwrap().contains("Original")
        });
        assert!(kept, "os perfis originais precisam continuar em uma cópia");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn saves_loads_and_preserves_damaged_file() {
        let dir = std::env::temp_dir().join(format!("wheel-app-test-{}", std::process::id()));
        let store = Store::new(&dir);
        assert_eq!(store.load(), (Config::default(), None));

        let mut config = Config::default();
        config.profiles[0].name = "Rali".into();
        store.save(&config).unwrap();
        assert_eq!(store.load(), (config, None));

        std::fs::write(dir.join("config.json"), "{ quebrado").unwrap();
        let (loaded, notice) = store.load();
        assert_eq!(loaded, Config::default());
        assert!(notice.unwrap().contains("cópia"));
        let backups = std::fs::read_dir(&dir).unwrap().filter(|f| {
            f.as_ref().unwrap().file_name().to_string_lossy().starts_with("config.danificado")
        });
        assert_eq!(backups.count(), 1);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
