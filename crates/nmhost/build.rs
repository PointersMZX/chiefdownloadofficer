// CDO's icon and version info in the program (Explorer, the taskbar, Task Manager, its Properties),
// as the app's (cdo-version's winres): the app's icon, from its folder.
const ICON: &str = "../app/assets/icons/app/mdm.ico";

fn main() {
    #[cfg(windows)]
    cdo_version::winres::embed(ICON, "Chief Download Officer browser connection");
    #[cfg(not(windows))]
    let _ = ICON;
}
