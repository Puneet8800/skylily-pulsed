use crate::types::{NetworkInterface, NetworkResponse};
use sysinfo::Networks;

pub struct NetworkCollector {
    networks: Networks,
}

impl NetworkCollector {
    pub fn new() -> Self {
        Self {
            networks: Networks::new_with_refreshed_list(),
        }
    }

    pub fn collect(&mut self) -> NetworkResponse {
        self.networks.refresh();

        let interfaces: Vec<NetworkInterface> = self
            .networks
            .iter()
            .map(|(name, data)| NetworkInterface {
                name: name.clone(),
                ip: None, // Would need additional parsing
                mac: None,
                rx_bytes: data.received(),
                tx_bytes: data.transmitted(),
            })
            .collect();

        NetworkResponse { interfaces }
    }
}

impl Default for NetworkCollector {
    fn default() -> Self {
        Self::new()
    }
}
