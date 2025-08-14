// Простое логирование в файл

use std::fs::OpenOptions;
use std::io::Write;
use std::sync::Mutex;

#[derive(Debug)]
pub struct Logger {
    file: Mutex<std::fs::File>,
}

impl Logger {
    pub fn new(log_path: &str) -> Result<Self, std::io::Error> {
        let file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(log_path)?;
        
        Ok(Self {
            file: Mutex::new(file),
        })
    }

    pub fn log(&self, message: &str) {
        if let Ok(mut file) = self.file.lock() {
            let _ = writeln!(file, "{}", message);
            let _ = file.flush();
        }
    }

    pub fn log_transaction(&self, signature: &str, slot: u64, action: &str) {
        self.log(&format!("TX {} slot={} action={}", signature, slot, action));
    }

    pub fn log_instruction(&self, signature: &str, direction: &str, mint: &str, amount: u64) {
        self.log(&format!("INSTRUCTION {} dir={} mint={} amount={}", signature, direction, mint, amount));
    }

    pub fn log_graduation(&self, mint: &str, slot: u64, virtual_balance: u64) {
        self.log(&format!("GRADUATION mint={} slot={} balance={}", mint, slot, virtual_balance));
    }

    pub fn log_error(&self, error: &str) {
        self.log(&format!("ERROR: {}", error));
    }
}
