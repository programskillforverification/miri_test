//@only-target: linux
//@compile-flags: -Zmiri-disable-isolation
//@run-native

use std::net::UdpSocket;
use std::os::fd::AsRawFd;

fn main() {
    let socket = UdpSocket::bind("[::1]:0").unwrap();
    // Offset one byte from an int-aligned address, with four readable bytes left.
    let mut storage = [0_i32; 2];
    let value = unsafe { storage.as_mut_ptr().cast::<u8>().add(1).cast::<i32>() };
    unsafe { value.write_unaligned(25) };

    let result = unsafe {
        libc::setsockopt(
            socket.as_raw_fd(),
            libc::IPPROTO_IPV6,
            libc::IPV6_UNICAST_HOPS,
            value.cast(),
            size_of::<i32>() as libc::socklen_t,
        )
    };
    assert_eq!(result, 0, "{}", std::io::Error::last_os_error());
}
