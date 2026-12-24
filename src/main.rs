mod _constants;
mod appregistry;
mod os;

use _constants::OPERATING_SYSTEMS;
use appregistry::linux_registry;
use os::get_os;

fn main() {
    let _names = linux_registry();
    let operating_system: &str = std::env::consts::OS;
    get_os(operating_system);
    dbg!(OPERATING_SYSTEMS);
}
