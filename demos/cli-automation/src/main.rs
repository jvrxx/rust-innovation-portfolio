use chacha20poly1305::aead::Aead;
use chacha20poly1305::{ChaCha20Poly1305, KeyInit, Nonce};
use clap::Parser;
use rand::rngs::OsRng;
use rand::Rng;
use std::fs;
use std::io::{self, ErrorKind};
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
    if let Err(error) = run() {
        eprintln!("Error: {error}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Enkripsi { input, output, key } => {
            let data = fs::read(&input)?;
            let cipher = encrypt(&data, &key)?;
            fs::write(&output, &cipher)?;
            println!("✅ File dienkripsi: {:?} -> {:?}", input, output);
        }
        Commands::Dekripsi { input, output, key } => {
            let data = fs::read(&input)?;
            let plain = decrypt(&data, &key)?;
            fs::write(&output, &plain)?;
            println!("✅ File didekripsi: {:?} -> {:?}", input, output);
        }
    }

    Ok(())
}

fn parse_key(key_str: &str) -> Result<Zeroizing<[u8; 32]>, io::Error> {
    let key: [u8; 32] = key_str
        .as_bytes()
        .try_into()
        .map_err(|_| io::Error::new(ErrorKind::InvalidInput, "Kunci harus tepat 32 byte UTF-8"))?;
    Ok(Zeroizing::new(key))
}

fn encrypt(data: &[u8], key_str: &str) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let key = parse_key(key_str)?;
    let cipher = ChaCha20Poly1305::new_from_slice(&key[..])
        .map_err(|_| io::Error::new(ErrorKind::InvalidInput, "Format kunci tidak valid"))?;

    let nonce: [u8; 12] = OsRng.gen();
    let nonce = Nonce::from_slice(&nonce);

    let mut ciphertext = cipher
        .encrypt(nonce, data)
        .map_err(|_| io::Error::other("Enkripsi gagal"))?;

    // Gabungkan nonce + ciphertext agar bisa didekripsi nanti
    let mut result = nonce.to_vec();
    result.append(&mut ciphertext);
    Ok(result)
}

fn decrypt(data: &[u8], key_str: &str) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    if data.len() < 12 + 16 {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            "Data terlalu pendek untuk menyimpan nonce dan tag autentikasi",
        )
        .into());
    }

    let (nonce_bytes, ciphertext) = data.split_at(12);
    let nonce = Nonce::from_slice(nonce_bytes);

    let key = parse_key(key_str)?;
    let cipher = ChaCha20Poly1305::new_from_slice(&key[..])
        .map_err(|_| io::Error::new(ErrorKind::InvalidInput, "Format kunci tidak valid"))?;

    let plaintext = cipher
        .decrypt(nonce, ciphertext)
        .map_err(|_| io::Error::new(ErrorKind::InvalidData, "Kunci salah atau data rusak"))?;
    Ok(plaintext)
}

#[cfg(test)]
mod tests {
    use super::{decrypt, encrypt};

    const KEY: &str = "0123456789abcdef0123456789abcdef";

    #[test]
    fn encrypt_rejects_keys_with_invalid_length() {
        assert!(encrypt(b"secret", "short").is_err());
        assert!(encrypt(b"secret", "0123456789abcdef0123456789abcdef!").is_err());
    }

    #[test]
    fn encrypt_and_decrypt_round_trip() {
        let plaintext = b"sample backup contents";
        let encrypted = encrypt(plaintext, KEY).unwrap();

        assert_eq!(decrypt(&encrypted, KEY).unwrap(), plaintext);
    }

    #[test]
    fn decrypt_rejects_wrong_keys_and_truncated_data() {
        let encrypted = encrypt(b"secret", KEY).unwrap();
        let wrong_key = "fedcba9876543210fedcba9876543210";

        assert!(decrypt(&encrypted, wrong_key).is_err());
        assert!(decrypt(&encrypted[..27], KEY).is_err());
    }
}
