use std::env;
use std::io;
use std::mem::size_of_val;
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};

fn main() {
    let mut args = env::args().skip(1);
    let option = match args.next().as_deref() {
        Some("unicast") => libc::IPV6_UNICAST_HOPS,
        Some("multicast") => libc::IPV6_MULTICAST_HOPS,
        _ => panic!("expected unicast or multicast"),
    };
    let fd = unsafe { libc::socket(libc::AF_INET6, libc::SOCK_DGRAM, 0) };
    assert!(fd >= 0, "socket failed: {}", io::Error::last_os_error());
    let socket = unsafe { OwnedFd::from_raw_fd(fd) };

    // The array starts at an i32-aligned address. Offset 1 is always unaligned.
    let mut storage = [0_i32; 2];
    let base = storage.as_mut_ptr().cast::<u8>();
    let int_len = size_of_val(&storage[0]);
    let (offset, len) = match args.next().as_deref() {
        Some("aligned") => (0, int_len),
        Some("unaligned") => (1, int_len),
        Some("oversized") => (0, size_of_val(&storage)),
        _ => panic!("expected aligned, unaligned or oversized"),
    };
    let value = unsafe { base.add(offset) };
    unsafe { value.cast::<i32>().write_unaligned(25) };
    let rc = unsafe {
        libc::setsockopt(
            socket.as_raw_fd(),
            libc::IPPROTO_IPV6,
            option,
            value.cast(),
            len as _,
        )
    };
    assert_eq!(rc, 0, "setsockopt failed: {}", io::Error::last_os_error());

    let mut hops: libc::c_int = 0;
    let mut out_len = size_of_val(&hops) as libc::socklen_t;
    let rc = unsafe {
        libc::getsockopt(
            socket.as_raw_fd(),
            libc::IPPROTO_IPV6,
            option,
            (&raw mut hops).cast(),
            &mut out_len,
        )
    };
    assert_eq!(rc, 0, "getsockopt failed: {}", io::Error::last_os_error());
    assert_eq!(out_len as usize, int_len);
    assert_eq!(hops, 25);
    println!("read back {hops}");
}
