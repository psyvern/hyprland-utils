use std::collections::HashMap;

use hyprland::shared::{Address, HyprData};
use itertools::Itertools;
use url::Url;
use zbus::{Connection, Result, proxy};

#[proxy(
    interface = "org.freedesktop.FileManager1",
    default_service = "org.freedesktop.FileManager1",
    default_path = "/org/freedesktop/FileManager1"
)]
trait FileManager {
    #[zbus(property)]
    fn open_windows_with_locations(&self) -> Result<HashMap<String, Vec<String>>>;
}

pub fn get_nautilus(address: Address) -> Option<Url> {
    let mut clients = hyprland::data::Clients::get()
        .ok()?
        .into_iter()
        .filter(|x| x.initial_class == "org.gnome.Nautilus")
        .sorted_by_key(|x| u64::from_str_radix(&x.stable_id, 16).ok());

    clients
        .position(|x| x.address == address)
        .and_then(|index| {
            zbus::block_on(async {
                let connection = Connection::session().await.ok()?;

                // `proxy` macro creates `MyGreeterProxy` based on `MyGreeter` trait.
                let proxy = FileManagerProxy::new(&connection).await.ok()?;
                let reply = proxy.open_windows_with_locations().await.ok()?;

                reply
                    .into_iter()
                    .flat_map(|(k, v)| {
                        let k = k.rsplit_once('/')?.1;
                        let k: usize = k.parse().ok()?;
                        Some((k, v))
                    })
                    .sorted_by_key(|(x, _)| *x)
                    .flat_map(|(_, x)| x.first().and_then(|x| x.parse().ok()))
                    .nth(index)
            })
        })
}
