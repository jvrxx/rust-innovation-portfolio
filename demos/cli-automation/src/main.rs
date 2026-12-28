use chacha20poly1305::aead::Aead;
use chacha20poly1305::{ChaCha20Poly1305, KeyInit, Nonce};
use clap::Parser;
use rand::rngs::OsRng;
use rand::Rng;
use std::fs;
use std::path::PathBuf;
use zeroize::Zeroizing;

#[derive(Parser)]
#[command(name = "secure-backup")]
#[command(about = "Enkripsi dan cadangkan file secara aman")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(clap::Subcommand)]
enum Commands {
    Enkripsi {
        #[arg(short, long)]
        input: PathBuf,
        #[arg(short, long)]
        output: PathBuf,
        #[arg(short, long)]
        key: String,
    },
    Dekripsi {
        #[arg(short, long)]
        input: PathBuf,
        #[arg(short, long)]
        output: PathBuf,
        #[arg(short, long)]
        key: String,
    },
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Enkripsi { input, output, key } => {
            let data = fs::read(&input).expect("Gagal membaca file input");
            let cipher = encrypt(&data, &key);
            fs::write(&output, &cipher).expect("Gagal menulis file output");
            println!("✅ File dienkripsi: {:?} -> {:?}", input, output);
        }
        Commands::Dekripsi { input, output, key } => {
            let data = fs::read(&input).expect("Gagal membaca file terenkripsi");
            let plain = decrypt(&data, &key).expect("Gagal dekripsi");
            fs::write(&output, &plain).expect("Gagal menulis file output");
            println!("✅ File didekripsi: {:?} -> {:?}", input, output);
        }
    }
}

fn encrypt(data: &[u8], key_str: &str) -> Vec<u8> {
    let key = Zeroizing::new(key_str.as_bytes().to_vec());
    let cipher = ChaCha20Poly1305::new_from_slice(&key[..32]).expect("Kunci harus 32 byte");

    let nonce: [u8; 12] = OsRng.gen();
    let nonce = Nonce::from_slice(&nonce);

    let mut ciphertext = cipher.encrypt(nonce, data).expect("Enkripsi gagal");

    // Gabungkan nonce + ciphertext agar bisa didekripsi nanti
    let mut result = nonce.to_vec().to_vec();
    result.append(&mut ciphertext);
    result
}

fn decrypt(data: &[u8], key_str: &str) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    if data.len() < 12 {
        return Err("Data terlalu pendek untuk menyimpan nonce".into());
    }

    let (nonce_bytes, ciphertext) = data.split_at(12);
    let nonce = Nonce::from_slice(nonce_bytes);

    let key = Zeroizing::new(key_str.as_bytes().to_vec());
    let cipher = ChaCha20Poly1305::new_from_slice(&key[..32])
        .map_err(|e| format!("invalid key length: {e}"))?;

    let plaintext = cipher
        .decrypt(nonce, ciphertext)
        .map_err(|e| format!("decrypt failed: {e}"))?;
    Ok(plaintext)
}
