use std::path::PathBuf;

use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::sync::mpsc;

use crate::modules::errors::Result;

#[derive(Debug, Clone)]
pub enum InputSource {
    File(PathBuf),
    Stdin,
}

pub async fn stream_lines(source: InputSource, tx: mpsc::Sender<String>) -> Result<()> {
    match source {
        InputSource::File(path) => {
            let file = tokio::fs::File::open(path).await?;
            let mut reader = BufReader::new(file).lines();
            while let Some(line) = reader.next_line().await? {
                if tx.send(line).await.is_err() {
                    break;
                }
            }
        }
        InputSource::Stdin => {
            let stdin = tokio::io::stdin();
            let mut reader = BufReader::new(stdin).lines();
            while let Some(line) = reader.next_line().await? {
                if tx.send(line).await.is_err() {
                    break;
                }
            }
        }
    }
    Ok(())
}
