use std::net::TcpListener;
use std::io::{Read, Write};

fn main() -> std::io::Result<()> {
    println!("🚀 QubitCoin P2P Node v1.0 Initializing...");
    println!("Architect: MTA | Protocol: TCP/IP\n");

    // 1. Apne Node ko 127.0.0.1 (Localhost) par Port 8080 par bind karo
    let listener = TcpListener::bind("127.0.0.1:8080")?;
    println!("👂 Node is LISTENING on port 8080...");
    println!("⏳ Waiting for other nodes to connect...\n");

    // 2. Har naye incoming connection ko accept karo
    for stream in listener.incoming() {
        match stream {
            Ok(mut stream) => {
                println!("✅ ==========================================");
                println!("✅ New Node Connected to MTA Network!");
                println!("✅ ==========================================");
                
                // Ek naya Thread start karo taaki server busy na ho
                std::thread::spawn(move || {
                    let mut buffer = [0; 512];
                    
                    loop {
                        // Data padho (Read)
                        match stream.read(&mut buffer) {
                            Ok(n) if n > 0 => {
                                let received = String::from_utf8_lossy(&buffer[..n]);
                                println!("📩 Received Data: {}", received.trim());
                                
                                // Doosre node ko Reply (Acknowledgement) bhejo
                                let response = "ACK: Block Received & Verified by MTA Node!\n";
                                stream.write_all(response.as_bytes()).unwrap();
                            }
                            _ => {
                                println!("👋 Node Disconnected.");
                                break;
                            }
                        }
                    }
                });
            }
            Err(e) => println!("❌ Connection failed: {}", e),
        }
    }
    Ok(())
}
