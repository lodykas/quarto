use std::net::UdpSocket;
use std::net::{ToSocketAddrs, SocketAddr};


fn main() {
    let socket = UdpSocket::bind("0.0.0.0:12345").expect("can't bind");
    let mut buf = [0; 40];
    while let Ok((n, source)) = socket.recv_from(&mut buf){
        let msg = std::str::from_utf8(&buf[..n]).expect("invalid utf8");
        println!("{}", msg);
    }
}
