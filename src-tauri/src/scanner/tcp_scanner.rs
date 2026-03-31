use socket2::{Domain, Socket, Type};
use std::net::SocketAddr;
use std::time::Duration;
use tokio::sync::mpsc;

#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct ScanResult {
    pub ip: String,
    pub port: u16,
    pub is_open: bool,
    pub scan_time_ms: u64,
}

pub async fn scan_port(ip: &str, port: u16, timeout_ms: u64) -> ScanResult {
    let addr: SocketAddr = format!("{}:{}", ip, port)
        .parse()
        .expect("Invalid address");

    let start = std::time::Instant::now();

    let is_open = tokio::task::spawn_blocking(move || {
        let socket = match Socket::new(Domain::IPV4, Type::STREAM, None) {
            Ok(s) => s,
            Err(_) => return false,
        };

        if let Ok(_) = socket.set_nonblocking(true) {
            let result = socket.connect(&addr.into());
            match result {
                Ok(_) => true,
                Err(e) => {
                    if e.raw_os_error() == Some(115) || e.raw_os_error() == Some(36) {
                        std::thread::sleep(Duration::from_millis(timeout_ms));
                        socket.connect(&addr.into()).is_ok()
                    } else {
                        false
                    }
                }
            }
        } else {
            false
        }
    })
    .await
    .unwrap_or(false);

    let scan_time_ms = start.elapsed().as_millis() as u64;

    ScanResult {
        ip: ip.to_string(),
        port,
        is_open,
        scan_time_ms,
    }
}

pub async fn scan_ips(
    ips: Vec<String>,
    port: u16,
    concurrency: usize,
    progress_tx: mpsc::UnboundedSender<ScanProgress>,
) -> Vec<ScanResult> {
    use tokio::sync::Semaphore;
    use std::sync::{Arc, atomic::{AtomicUsize, Ordering}};

    let semaphore = Arc::new(Semaphore::new(concurrency));
    let total = ips.len();
    let scanned = Arc::new(AtomicUsize::new(0));
    let mut results = Vec::new();

    let mut handles = Vec::new();

    for ip in ips {
        let permit = semaphore.clone().acquire_owned().await.unwrap();
        let progress_tx = progress_tx.clone();
        let scanned = scanned.clone();
        let port = port;

        let handle = tokio::spawn(async move {
            let result = scan_port(&ip, port, 1000).await;
            drop(permit);

            let current = scanned.fetch_add(1, Ordering::SeqCst) + 1;

            let _ = progress_tx.send(ScanProgress {
                scanned: current,
                total,
                current_ip: ip.clone(),
                open_ports: if result.is_open { 1 } else { 0 },
            });

            result
        });

        handles.push(handle);
    }

    for handle in handles {
        if let Ok(result) = handle.await {
            results.push(result);
        }
    }

    results
}

#[derive(Clone, serde::Serialize)]
pub struct ScanProgress {
    pub scanned: usize,
    pub total: usize,
    pub current_ip: String,
    pub open_ports: usize,
}
