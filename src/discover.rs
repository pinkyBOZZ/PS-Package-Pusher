//! Finds consoles running RPI on the local network ("Find console" in Settings).

use crate::net::pc_ip_for;
use crate::rpi::{Client, RpiDialect, RpiError};
use std::net::{Ipv4Addr, SocketAddr, SocketAddrV4, TcpStream, ToSocketAddrs};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;
use std::time::Duration;

const PROBE_TIMEOUT: Duration = Duration::from_millis(700);
const MAX_THREADS: usize = 128;
// shortcut: 4 networks, when a PC has more real LANs than that (virtual adapters crowd out the real one): raise the cap
const MAX_NETWORKS: usize = 4;

/// RPI consoles on the local networks; `pc_ip` is the PC address typed in Settings, if any.
pub fn find(port: u16, pc_ip: Option<Ipv4Addr>) -> Vec<Ipv4Addr> {
    scan(&hosts(&local_addrs(port, pc_ip)), port)
}

/// The PC's own addresses, most relevant first (filtered to private ones by `hosts`).
fn local_addrs(port: u16, pc_ip: Option<Ipv4Addr>) -> Vec<Ipv4Addr> {
    let mut v: Vec<Ipv4Addr> = pc_ip.into_iter().collect();
    // documentation address: only the route is looked up, no packet is sent
    v.extend(pc_ip_for(Ipv4Addr::new(192, 0, 2, 1), port).ok());
    if let Ok(name) = std::env::var("COMPUTERNAME")
        && let Ok(addrs) = (name.as_str(), 0u16).to_socket_addrs()
    {
        v.extend(addrs.filter_map(|a| match a {
            SocketAddr::V4(a) => Some(*a.ip()),
            SocketAddr::V6(_) => None,
        }));
    }
    v
}

/// Private addresses only (nothing public is ever probed), one entry per network, expanded to .1-.254.
pub fn hosts(locals: &[Ipv4Addr]) -> Vec<Ipv4Addr> {
    let mut nets: Vec<[u8; 3]> = Vec::new();
    for ip in locals.iter().filter(|ip| ip.is_private()) {
        let [a, b, c, _] = ip.octets();
        if !nets.contains(&[a, b, c]) && nets.len() < MAX_NETWORKS {
            nets.push([a, b, c]);
        }
    }
    // shortcut: every network is taken as a /24, std has no subnet mask; a bigger LAN needs its console IP typed in Settings. Upgrade: read the mask with GetAdaptersAddresses
    nets.iter()
        .flat_map(|&[a, b, c]| (1..=254).map(move |d| Ipv4Addr::new(a, b, c, d)))
        .collect()
}

/// Hosts that answer as RPI on `port`, sorted.
pub fn scan(hosts: &[Ipv4Addr], port: u16) -> Vec<Ipv4Addr> {
    let next = AtomicUsize::new(0);
    let mut found: Vec<Ipv4Addr> = thread::scope(|s| {
        let workers: Vec<_> = (0..hosts.len().min(MAX_THREADS))
            .map(|_| {
                s.spawn(|| {
                    let mut ok = Vec::new();
                    loop {
                        let Some(&ip) = hosts.get(next.fetch_add(1, Ordering::Relaxed)) else {
                            return ok;
                        };
                        if is_rpi(ip, port) {
                            ok.push(ip);
                        }
                    }
                })
            })
            .collect();
        workers
            .into_iter()
            .flat_map(|w| w.join().unwrap())
            .collect()
    });
    found.sort();
    found.dedup();
    found
}

fn is_rpi(ip: Ipv4Addr, port: u16) -> bool {
    // a TCP accept alone is not enough: other devices listen on the same port
    let open =
        TcpStream::connect_timeout(&SocketAddrV4::new(ip, port).into(), PROBE_TIMEOUT).is_ok();
    open && matches!(
        Client::new(ip, port, RpiDialect::default())
            .is_exists("CUSA00000")
            .0,
        Ok(_) | Err(RpiError::Fail { .. })
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mock::{Mock, MockConfig};
    use std::io::Write;
    use std::net::TcpListener;
    use std::sync::Arc;
    use std::sync::atomic::AtomicBool;

    fn ip(a: u8, b: u8, c: u8, d: u8) -> Ipv4Addr {
        Ipv4Addr::new(a, b, c, d)
    }

    #[test]
    fn hosts_filter_dedupe_cap() {
        assert!(hosts(&[ip(8, 8, 8, 8)]).is_empty());
        assert!(hosts(&[ip(127, 0, 0, 1)]).is_empty());
        let two = hosts(&[ip(192, 168, 1, 10), ip(192, 168, 1, 50)]);
        assert_eq!(two.len(), 254);
        assert_eq!(two[0], ip(192, 168, 1, 1));
        assert_eq!(two[253], ip(192, 168, 1, 254));
        assert!(!two.contains(&ip(192, 168, 1, 0)));
        assert!(!two.contains(&ip(192, 168, 1, 255)));
        let many: Vec<_> = (0..6).map(|i| ip(10, 0, i, 5)).collect();
        let capped = hosts(&many);
        assert_eq!(capped.len(), MAX_NETWORKS * 254);
        assert_eq!(capped[0], ip(10, 0, 0, 1));
        assert!(capped.iter().all(|h| h.octets()[2] < MAX_NETWORKS as u8));
        let mixed = hosts(&[ip(8, 8, 8, 8), ip(172, 16, 3, 9), ip(10, 0, 0, 2)]);
        assert_eq!(mixed.len(), 2 * 254);
        assert_eq!(mixed[0], ip(172, 16, 3, 1));
    }

    #[test]
    fn scan_returns_only_rpi() {
        let lo = |d: u8| ip(127, 0, 0, d);
        // the port may be taken on .3 or .4 by another process: try another one
        let (first, second, garbage, port) = (0..20)
            .find_map(|_| {
                let first = Mock::start(SocketAddrV4::new(lo(2), 0), MockConfig::default()).ok()?;
                let port = first.addr.port();
                match (
                    Mock::start(SocketAddrV4::new(lo(3), port), MockConfig::default()),
                    TcpListener::bind((lo(4), port)),
                ) {
                    (Ok(second), Ok(garbage)) => Some((first, second, garbage, port)),
                    (second, _) => {
                        first.stop();
                        if let Ok(second) = second {
                            second.stop();
                        }
                        None
                    }
                }
            })
            .expect("no free port on 127.0.0.2-4");
        let stop = Arc::new(AtomicBool::new(false));
        let stop2 = stop.clone();
        thread::spawn(move || {
            for mut c in garbage.incoming().flatten() {
                if stop2.load(Ordering::SeqCst) {
                    break;
                }
                let _ = c.write_all(b"garbage, not HTTP\r\n");
            }
        });

        let all: Vec<Ipv4Addr> = (2..=6).map(lo).collect();
        assert_eq!(scan(&all, port), vec![lo(2), lo(3)]);

        first.stop();
        second.stop();
        stop.store(true, Ordering::SeqCst);
        let _ = TcpStream::connect((lo(4), port));
    }
}
