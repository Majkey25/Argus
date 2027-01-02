//! The network adapter details page: how the adapter reaches its network. Its
//! own addresses are on the overview.
use super::disk_details::widest;
use super::network::AddressCopy;
use super::*;
use argus_core::hardware::NicInfo;

/// Room for an IPv4 address and its button beside the names at the base font
/// size; with less, the names go above.
const VALUE_MIN: f32 = 130.;

impl Desktop {
    pub(super) fn nic_details(
        &self,
        info: &NicInfo,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let addresses = &info.addresses;
        let rows = [
            (
                "mask",
                "performance.network.subnetMask",
                &addresses.subnet_masks,
                AddressCopy {
                    action: "performance.network.copySubnetMask",
                    what: "performance.network.copied.subnetMask",
                },
            ),
            (
                "gateway",
                "performance.network.gateway",
                &addresses.gateways,
                AddressCopy {
                    action: "performance.network.copyGateway",
                    what: "performance.network.copied.gateway",
                },
            ),
            (
                "dns",
                "performance.network.dns",
                &addresses.dns,
                AddressCopy {
                    action: "performance.network.copyDns",
                    what: "performance.network.copied.dns",
                },
            ),
        ];
        // One line for an adapter without any of them; one that has some
        // shows which of them are missing.
        if rows.iter().all(|(_, _, list, _)| list.is_empty()) {
            return self.perf_note(label("performance.network.noIpConfig"));
        }
        let size = theme::font(13.);
        let names = rows.each_ref().map(|(_, name, ..)| label(name));
        let names = names.iter().map(String::as_str);
        let names = widest(names, size, FontWeight::NORMAL, window, cx);
        // The card's content box, and the gap between names and values.
        let room = self.detail_width(window) - 34. - 20. - names;
        let beside = room >= VALUE_MIN * f32::from(size) / 13.;
        let rows: Vec<_> = rows
            .into_iter()
            .map(|(id, name, list, copy)| {
                let id = format!("nic-{}-{id}", info.id);
                (
                    label(name),
                    self.addresses(id, list.clone(), copy, window, cx),
                )
            })
            .collect();
        let body = if beside {
            self.info_list(rows)
        } else {
            div()
                .flex()
                .flex_col()
                .gap(px(10.))
                .children(rows.into_iter().map(|(name, value)| {
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(2.))
                        .child(div().text_color(self.nav.palette.muted).child(name))
                        .child(value)
                }))
                .into_any_element()
        };
        self.card(
            label("performance.network.ipConfig"),
            None,
            None,
            false,
            body,
        )
    }
}
