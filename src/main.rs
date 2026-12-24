mod appregistry;
mod os;

use appregistry::linux_registry;
use os::get_os;

fn main() {
    let names = linux_registry();
    let operating_system: &str = std::env::consts::OS;
    get_os(operating_system);
    dbg!(names);
}
