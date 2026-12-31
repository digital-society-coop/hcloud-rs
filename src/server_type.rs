use std::{
    cmp::Ordering,
    ops::{Bound, RangeBounds},
};

use crate::openapi;

/// Criteria for selecting a server type.
#[derive(Clone, Copy, Debug, Default)]
pub struct ServerTypeCriteria<'a> {
    /// Match a specific architecture.
    pub architecture: Option<openapi::types::ListServerTypesResponseServerTypesItemArchitecture>,

    /// Match a specific category (e.g. "cost_optimized", "regular_purpose").
    pub category: Option<&'a str>,

    /// Match a range of CPU cores.
    pub cores: Option<(Bound<f64>, Bound<f64>)>,

    /// Match a specific CPU type.
    pub cpu_type: Option<openapi::types::ListServerTypesResponseServerTypesItemCpuType>,

    /// Match a range of disk sizes.
    pub disk: Option<(Bound<f64>, Bound<f64>)>,

    /// Match on location characteristics.
    ///
    /// By default only available, non-deprecated locations match.
    pub location: ServerTypeLocationCriteria<'a>,

    /// Match a range of memory sizes.
    pub memory: Option<(Bound<f64>, Bound<f64>)>,

    /// Match a range of prices.
    pub price: Option<ServerTypePriceCriteria>,

    /// Match a specific storage type.
    pub storage_type: Option<openapi::types::ListServerTypesResponseServerTypesItemStorageType>,
}

/// Server type Location criteria.
///
/// By default only available, non-deprecated locations match.
#[derive(Clone, Copy, Debug, Default)]
pub struct ServerTypeLocationCriteria<'a> {
    /// The name of the Location in which the server type is available.
    pub name: Option<&'a str>,

    /// Whether to match only when the server type is recommended in a Location.
    pub only_recommended: bool,

    /// Whether to match when the server type is not available in a Location.
    pub include_unavailable: bool,

    /// Whether to match when the server type is deprecated in a Location.
    pub include_deprecated: bool,
}

/// Server type pricing criteria.
#[derive(Clone, Copy, Debug, Default)]
pub struct ServerTypePriceCriteria {
    /// Match a range of free traffic per month in bytes.
    pub included_traffic: Option<(Bound<i64>, Bound<i64>)>,

    /// Match a range of hourly price (gross).
    pub price_hourly_gross: Option<(Bound<f64>, Bound<f64>)>,

    /// Match a range of hourly price (net).
    pub price_hourly_net: Option<(Bound<f64>, Bound<f64>)>,

    /// Match a range of monthly price (gross).
    pub price_monthly_gross: Option<(Bound<f64>, Bound<f64>)>,

    /// Match a range of monthly price (net).
    pub price_monthly_net: Option<(Bound<f64>, Bound<f64>)>,

    /// Match a range of additional traffic price per TB (gross).
    pub price_per_tb_traffic_gross: Option<(Bound<f64>, Bound<f64>)>,

    /// Match a range of additional traffic price per TB (net).
    pub price_per_tb_traffic_net: Option<(Bound<f64>, Bound<f64>)>,
}

impl ServerTypeCriteria<'_> {
    /// Check if the server type matches the criteria.
    pub fn matches(
        &self,
        server_type: &openapi::types::ListServerTypesResponseServerTypesItem,
    ) -> bool {
        self.architecture
            .is_none_or(|arch| server_type.architecture == arch)
            && self
                .category
                .is_none_or(|category| server_type.category.as_deref() == Some(category))
            && self
                .cores
                .is_none_or(|cores| cores.contains(&server_type.cores))
            && self
                .cpu_type
                .is_none_or(|cpu_type| server_type.cpu_type == cpu_type)
            && self
                .disk
                .is_none_or(|disk| disk.contains(&server_type.disk))
            && server_type
                .locations
                .iter()
                .any(|l| self.location.matches(l))
            && self
                .memory
                .is_none_or(|memory| memory.contains(&server_type.memory))
            && self.price.is_none_or(|price| {
                server_type.prices.iter().any(|p| {
                    price.matches(p)
                        // Also restrict to matching locations
                        && server_type
                            .locations
                            .iter()
                            .find(|l| l.name == p.location)
                            .is_some_and(|l| self.location.matches(l))
                })
            })
            && self
                .storage_type
                .is_none_or(|storage_type| server_type.storage_type == storage_type)
    }

    /// Find the cheapest server type and location matching the criteria (based on hourly net price).
    pub fn cheapest<'s>(
        &self,
        server_types: impl IntoIterator<
            Item = &'s openapi::types::ListServerTypesResponseServerTypesItem,
        >,
    ) -> Option<(
        &'s openapi::types::ListServerTypesResponseServerTypesItem,
        &'s str,
    )> {
        let (server_type, location, _) = server_types
            .into_iter()
            .filter_map(|server_type| {
                if !self.matches(server_type) {
                    return None;
                }

                // Get the cheapest matching location/price
                server_type
                    .prices
                    .iter()
                    .filter_map(|price| {
                        if !self.price.is_none_or(|p| p.matches(price)) {
                            return None;
                        }

                        let location = server_type
                            .locations
                            .iter()
                            .find(|l| l.name == price.location)?;

                        if !self.location.matches(location) {
                            return None;
                        }

                        Some((server_type, &price.location, &price.price_hourly.net))
                    })
                    .min_by(|(_, _, a), (_, _, b)| cmp_price(a, b))
            })
            .min_by(|(_, _, a), (_, _, b)| cmp_price(a, b))?;

        Some((server_type, location))
    }
}

impl ServerTypeLocationCriteria<'_> {
    /// Check whether a server type's location matches the criteria.
    pub fn matches(
        &self,
        location: &openapi::types::ListServerTypesResponseServerTypesItemLocationsItem,
    ) -> bool {
        self.name.is_none_or(|name| location.name == name)
            && (!self.only_recommended || location.recommended)
            && (self.include_unavailable || location.available)
            && (self.include_deprecated || location.deprecation.is_none())
    }
}

impl ServerTypePriceCriteria {
    /// Check whether a server type's price matches the criteria.
    pub fn matches(
        &self,
        price: &openapi::types::ListServerTypesResponseServerTypesItemPricesItem,
    ) -> bool {
        self.included_traffic
            .is_none_or(|range| range.contains(&price.included_traffic))
            && self
                .price_hourly_gross
                .is_none_or(|range| range.contains(&parse_price(&price.price_hourly.gross)))
            && self
                .price_hourly_net
                .is_none_or(|range| range.contains(&parse_price(&price.price_hourly.net)))
            && self
                .price_monthly_gross
                .is_none_or(|range| range.contains(&parse_price(&price.price_monthly.gross)))
            && self
                .price_monthly_net
                .is_none_or(|range| range.contains(&parse_price(&price.price_monthly.net)))
            && self
                .price_per_tb_traffic_gross
                .is_none_or(|range| range.contains(&parse_price(&price.price_per_tb_traffic.gross)))
            && self
                .price_per_tb_traffic_net
                .is_none_or(|range| range.contains(&parse_price(&price.price_per_tb_traffic.net)))
    }
}

fn parse_price(n: &str) -> f64 {
    n.parse().unwrap_or(f64::INFINITY)
}

fn cmp_price(a: &str, b: &str) -> Ordering {
    parse_price(a).total_cmp(&parse_price(b))
}

#[cfg(test)]
mod tests {
    use std::ops::Bound;

    use super::*;
    use crate::openapi;

    const ONE_TIB: i64 = 1i64 << 40;

    /// Snapshot of the real `list_server_types` API response: a JSON array of server
    /// type items, as returned by `GET /v1/server_types`.
    const FIXTURE: &str = include_str!("../tests/fixtures/server_types.json");

    /// Parse the fixture and convert into wrapper types.
    fn all_server_types() -> Vec<openapi::types::ListServerTypesResponseServerTypesItem> {
        serde_json::from_str(FIXTURE).expect("fixture should deserialize")
    }

    /// Sorted names of the server types matching the criteria.
    fn matching_names<'a>(
        server_types: &'a [openapi::types::ListServerTypesResponseServerTypesItem],
        criteria: &ServerTypeCriteria<'_>,
    ) -> Vec<&'a str> {
        let mut names: Vec<&str> = server_types
            .iter()
            .filter(|server_type| criteria.matches(server_type))
            .map(|server_type| server_type.name.as_str())
            .collect();
        names.sort_unstable();
        names
    }

    /// Location criteria accepting any location, so tests of other criteria
    /// dimensions are unaffected by the default's exclusion of unavailable and
    /// deprecated locations.
    fn any_location() -> ServerTypeLocationCriteria<'static> {
        ServerTypeLocationCriteria {
            include_unavailable: true,
            include_deprecated: true,
            ..Default::default()
        }
    }

    #[test]
    fn inclusive_location_criteria_match_everything() {
        let types = all_server_types();

        // The default criteria instead exclude the 7 types unavailable everywhere;
        // see `criteria_location_excludes_unavailable_by_default`.
        let criteria = ServerTypeCriteria {
            location: any_location(),
            ..Default::default()
        };
        assert_eq!(matching_names(&types, &criteria).len(), 25);
    }

    #[test]
    fn criteria_architecture() {
        let types = all_server_types();

        let arm = ServerTypeCriteria {
            architecture: Some(
                openapi::types::ListServerTypesResponseServerTypesItemArchitecture::Arm,
            ),
            location: any_location(),
            ..Default::default()
        };
        assert_eq!(
            matching_names(&types, &arm),
            ["cax11", "cax21", "cax31", "cax41"]
        );

        let x86 = ServerTypeCriteria {
            architecture: Some(
                openapi::types::ListServerTypesResponseServerTypesItemArchitecture::X86,
            ),
            location: any_location(),
            ..Default::default()
        };
        assert_eq!(matching_names(&types, &x86).len(), 21);
    }

    #[test]
    fn criteria_category() {
        let types = all_server_types();

        let cost_optimized = ServerTypeCriteria {
            category: Some("cost_optimized"),
            location: any_location(),
            ..Default::default()
        };
        assert_eq!(
            matching_names(&types, &cost_optimized),
            [
                "cax11", "cax21", "cax31", "cax41", "cx23", "cx33", "cx43", "cx53"
            ]
        );

        let regular_purpose = ServerTypeCriteria {
            category: Some("regular_purpose"),
            location: any_location(),
            ..Default::default()
        };
        assert_eq!(
            matching_names(&types, &regular_purpose),
            [
                "cpx11", "cpx12", "cpx21", "cpx22", "cpx31", "cpx32", "cpx41", "cpx42", "cpx51",
                "cpx52", "cpx62"
            ]
        );

        let general_purpose = ServerTypeCriteria {
            category: Some("general_purpose"),
            location: any_location(),
            ..Default::default()
        };
        assert_eq!(
            matching_names(&types, &general_purpose),
            ["ccx13", "ccx23", "ccx33", "ccx43", "ccx53", "ccx63"]
        );

        let unknown = ServerTypeCriteria {
            category: Some("nonexistent"),
            location: any_location(),
            ..Default::default()
        };
        assert!(matching_names(&types, &unknown).is_empty());
    }

    #[test]
    fn criteria_cpu_type() {
        let types = all_server_types();

        let dedicated = ServerTypeCriteria {
            cpu_type: Some(
                openapi::types::ListServerTypesResponseServerTypesItemCpuType::Dedicated,
            ),
            location: any_location(),
            ..Default::default()
        };
        assert_eq!(
            matching_names(&types, &dedicated),
            ["ccx13", "ccx23", "ccx33", "ccx43", "ccx53", "ccx63"]
        );

        let shared = ServerTypeCriteria {
            cpu_type: Some(openapi::types::ListServerTypesResponseServerTypesItemCpuType::Shared),
            location: any_location(),
            ..Default::default()
        };
        assert_eq!(matching_names(&types, &shared).len(), 19);
    }

    #[test]
    fn criteria_storage_type() {
        let types = all_server_types();

        // The snapshot contains no network-backed server types.
        let local = ServerTypeCriteria {
            storage_type: Some(
                openapi::types::ListServerTypesResponseServerTypesItemStorageType::Local,
            ),
            location: any_location(),
            ..Default::default()
        };
        assert_eq!(matching_names(&types, &local).len(), 25);

        let network = ServerTypeCriteria {
            storage_type: Some(
                openapi::types::ListServerTypesResponseServerTypesItemStorageType::Network,
            ),
            location: any_location(),
            ..Default::default()
        };
        assert!(matching_names(&types, &network).is_empty());
    }

    #[test]
    fn criteria_cores_range() {
        let types = all_server_types();

        let criteria = ServerTypeCriteria {
            cores: Some((Bound::Excluded(2.0), Bound::Included(4.0))),
            location: any_location(),
            ..Default::default()
        };
        let names = matching_names(&types, &criteria);
        assert!(names.contains(&"cpx21")); // 3 cores
        assert!(names.contains(&"cpx31")); // 4 cores, included upper bound
        assert!(!names.contains(&"cpx11")); // 2 cores, excluded lower bound
        assert!(!names.contains(&"cpx41")); // 8 cores
    }

    #[test]
    fn criteria_disk_range() {
        let types = all_server_types();

        let criteria = ServerTypeCriteria {
            disk: Some((Bound::Included(80.0), Bound::Included(160.0))),
            location: any_location(),
            ..Default::default()
        };
        let names = matching_names(&types, &criteria);
        assert!(names.contains(&"cpx21")); // 80 GB
        assert!(names.contains(&"cpx31")); // 160 GB
        assert!(!names.contains(&"cpx11")); // 40 GB
        assert!(!names.contains(&"cpx41")); // 240 GB
    }

    #[test]
    fn criteria_memory_range() {
        let types = all_server_types();

        let criteria = ServerTypeCriteria {
            memory: Some((Bound::Excluded(4.0), Bound::Included(16.0))),
            location: any_location(),
            ..Default::default()
        };
        let names = matching_names(&types, &criteria);
        assert!(names.contains(&"cpx31")); // 8 GB
        assert!(names.contains(&"cpx41")); // 16 GB, included upper bound
        assert!(!names.contains(&"cpx21")); // 4 GB, excluded lower bound
        assert!(!names.contains(&"cpx51")); // 32 GB
    }

    #[test]
    fn criteria_location_name() {
        let types = all_server_types();

        let criteria = ServerTypeCriteria {
            location: ServerTypeLocationCriteria {
                name: Some("ash"),
                // Isolate the name dimension: the default criteria also exclude
                // unavailable and deprecated locations.
                include_unavailable: true,
                include_deprecated: true,
                ..Default::default()
            },
            ..Default::default()
        };
        // Only the cpx1x and ccx lines are offered in ash.
        assert_eq!(
            matching_names(&types, &criteria),
            [
                "ccx13", "ccx23", "ccx33", "ccx43", "ccx53", "ccx63", "cpx11", "cpx21", "cpx31",
                "cpx41", "cpx51"
            ]
        );
    }

    #[test]
    fn criteria_location_excludes_unavailable_by_default() {
        let types = all_server_types();

        // The default location criteria only match available, non-deprecated
        // locations; opt in with `include_unavailable`/`include_deprecated` to
        // relax this.
        let criteria = ServerTypeCriteria::default();
        let names = matching_names(&types, &criteria);

        // Unavailable everywhere: the cax line and cx33/cx43/cx53.
        for excluded in ["cax11", "cax21", "cax31", "cax41", "cx33", "cx43", "cx53"] {
            assert!(!names.contains(&excluded), "{excluded} should be excluded");
        }
        assert_eq!(names.len(), 18);

        // Partially available types still match.
        assert!(names.contains(&"cx23")); // unavailable in hel1 only
        assert!(names.contains(&"cpx11")); // ash and hil remain available
    }

    #[test]
    fn criteria_location_only_recommended() {
        let types = all_server_types();

        let criteria = ServerTypeCriteria {
            location: ServerTypeLocationCriteria {
                only_recommended: true,
                // Isolate the recommended dimension: the default criteria also
                // exclude unavailable and deprecated locations.
                include_unavailable: true,
                include_deprecated: true,
                ..Default::default()
            },
            ..Default::default()
        };
        // The ccx and cpx2x lines recommend hel1.
        assert_eq!(
            matching_names(&types, &criteria),
            [
                "ccx13", "ccx23", "ccx33", "ccx43", "ccx53", "ccx63", "cpx12", "cpx22", "cpx32",
                "cpx42", "cpx52", "cpx62"
            ]
        );
    }

    #[test]
    fn criteria_location_name_and_availability() {
        let types = all_server_types();

        let criteria = ServerTypeCriteria {
            location: ServerTypeLocationCriteria {
                name: Some("fsn1"),
                // Default criteria: only available, non-deprecated locations.
                ..Default::default()
            },
            ..Default::default()
        };
        assert_eq!(
            matching_names(&types, &criteria),
            [
                "ccx13", "ccx23", "ccx33", "ccx43", "ccx53", "ccx63", "cpx12", "cpx22", "cpx32",
                "cpx42", "cpx52", "cpx62", "cx23"
            ]
        );
    }

    #[test]
    fn criteria_location_include_deprecated() {
        let types = all_server_types();

        // Every deprecated location in the fixture is also unavailable, and no type is
        // deprecated in all of its locations, so nothing is excluded here. The negative
        // case is covered by `synthetic_location_criteria_defaults_are_exclusive`.
        let criteria = ServerTypeCriteria {
            location: ServerTypeLocationCriteria {
                // Accept unavailable locations to isolate the deprecation dimension.
                include_unavailable: true,
                include_deprecated: false,
                ..Default::default()
            },
            ..Default::default()
        };
        assert_eq!(matching_names(&types, &criteria).len(), 25);
    }

    #[test]
    fn criteria_price_included_traffic() {
        let types = all_server_types();

        let criteria = ServerTypeCriteria {
            price: Some(ServerTypePriceCriteria {
                included_traffic: Some((Bound::Included(ONE_TIB), Bound::Included(ONE_TIB))),
                ..Default::default()
            }),
            location: any_location(),
            ..Default::default()
        };
        // Only cpx11 (ash/hil), ccx13 (ash/hil) and cpx22 (sin) price exactly 1 TiB;
        // everything else offers 0.5-20 TiB depending on location and size.
        assert_eq!(
            matching_names(&types, &criteria),
            ["ccx13", "cpx11", "cpx22"]
        );
    }

    #[test]
    fn criteria_price_hourly() {
        let types = all_server_types();

        let net = ServerTypeCriteria {
            price: Some(ServerTypePriceCriteria {
                price_hourly_net: Some((Bound::Unbounded, Bound::Included(0.01))),
                ..Default::default()
            }),
            location: any_location(),
            ..Default::default()
        };
        assert_eq!(matching_names(&types, &net), ["cax11", "cpx11", "cx23"]);

        // Gross equals net throughout this snapshot.
        let gross = ServerTypeCriteria {
            price: Some(ServerTypePriceCriteria {
                price_hourly_gross: Some((Bound::Unbounded, Bound::Included(0.01))),
                ..Default::default()
            }),
            location: any_location(),
            ..Default::default()
        };
        assert_eq!(matching_names(&types, &gross), ["cax11", "cpx11", "cx23"]);
    }

    #[test]
    fn criteria_price_monthly() {
        let types = all_server_types();

        let net = ServerTypeCriteria {
            price: Some(ServerTypePriceCriteria {
                price_monthly_net: Some((Bound::Included(5.0), Bound::Included(6.0))),
                ..Default::default()
            }),
            location: any_location(),
            ..Default::default()
        };
        assert_eq!(matching_names(&types, &net), ["cax11", "cpx11", "cx23"]);

        let gross = ServerTypeCriteria {
            price: Some(ServerTypePriceCriteria {
                price_monthly_gross: Some((Bound::Included(17.0), Bound::Included(17.5))),
                ..Default::default()
            }),
            location: any_location(),
            ..Default::default()
        };
        assert_eq!(matching_names(&types, &gross), ["cpx11", "cpx31"]);
    }

    #[test]
    fn criteria_price_per_tb_traffic() {
        let types = all_server_types();

        // Only the cax and cx lines lack the 7.4/TB price (neither offers sin).
        let seven_four = ServerTypeCriteria {
            price: Some(ServerTypePriceCriteria {
                price_per_tb_traffic_net: Some((Bound::Included(7.4), Bound::Included(7.4))),
                ..Default::default()
            }),
            location: any_location(),
            ..Default::default()
        };
        let names = matching_names(&types, &seven_four);
        assert_eq!(names.len(), 17);
        for excluded in [
            "cax11", "cax21", "cax31", "cax41", "cx23", "cx33", "cx43", "cx53",
        ] {
            assert!(!names.contains(&excluded), "{excluded} should be excluded");
        }

        // No price falls strictly between 1.0 and 7.4 per TB.
        let between = ServerTypeCriteria {
            price: Some(ServerTypePriceCriteria {
                price_per_tb_traffic_net: Some((Bound::Included(1.1), Bound::Excluded(7.3))),
                ..Default::default()
            }),
            location: any_location(),
            ..Default::default()
        };
        assert!(matching_names(&types, &between).is_empty());
    }

    #[test]
    fn criteria_price_combined() {
        let types = all_server_types();

        // At most 0.01/hr net AND 5.5-6.5/month net: only cax11 (0.0096, 5.99).
        // cpx11 and cx23 are 0.0088/hr but 5.49/month; cpx21 and friends are pricier.
        let criteria = ServerTypeCriteria {
            price: Some(ServerTypePriceCriteria {
                price_hourly_net: Some((Bound::Unbounded, Bound::Included(0.01))),
                price_monthly_net: Some((Bound::Included(5.5), Bound::Included(6.5))),
                ..Default::default()
            }),
            location: any_location(),
            ..Default::default()
        };
        assert_eq!(matching_names(&types, &criteria), ["cax11"]);
    }

    #[test]
    fn criteria_price_is_restricted_to_matching_locations() {
        let types = all_server_types();

        // cpx11's 0.0088/hr prices are in deprecated locations (fsn1, hel1, nbg1).
        // The default location criteria exclude deprecated locations, so those prices
        // cannot satisfy the criteria: cpx11 must not match even though it does have
        // a price in range.
        let criteria = ServerTypeCriteria {
            price: Some(ServerTypePriceCriteria {
                price_hourly_net: Some((Bound::Unbounded, Bound::Included(0.0088))),
                ..Default::default()
            }),
            ..Default::default()
        };
        assert_eq!(matching_names(&types, &criteria), ["cx23"]);
    }

    #[test]
    fn cheapest_default() {
        let types = all_server_types();
        let criteria = ServerTypeCriteria::default();

        let (chosen, location) = criteria.cheapest(types.iter()).unwrap();

        // The winner is the global minimum hourly net price: no price anywhere in
        // the fixture, deprecated locations included, is cheaper.
        let minimum = types
            .iter()
            .flat_map(|server_type| &server_type.prices)
            .map(|price| &price.price_hourly.net)
            .fold(f64::INFINITY, |a, b| f64::min(a, parse_price(b)));
        let chosen_price = chosen
            .prices
            .iter()
            .find(|price| price.location == location)
            .unwrap();
        assert_eq!(parse_price(&chosen_price.price_hourly.net), minimum);

        // cpx11 and cx23 both price 0.0088/hr, but cpx11's cheap prices are all in
        // deprecated, unavailable locations, so the default criteria rule it out.
        // cx23's fsn1 is the first of its available 0.0088/hr prices.
        assert_eq!(chosen.name, "cx23");
        assert_eq!(location, "fsn1");
    }

    #[test]
    fn cheapest_respects_price_and_location_coupling() {
        let types = all_server_types();

        // Prices at most 0.0088/hr in available, non-deprecated locations (the
        // default criteria): only cx23 qualifies.
        let criteria = ServerTypeCriteria {
            price: Some(ServerTypePriceCriteria {
                price_hourly_net: Some((Bound::Unbounded, Bound::Included(0.0088))),
                ..Default::default()
            }),
            ..Default::default()
        };
        let (chosen, location) = criteria.cheapest(types.iter()).unwrap();
        assert_eq!(chosen.name, "cx23");
        assert_eq!(location, "fsn1");
    }

    #[test]
    fn cheapest_only_recommended() {
        let types = all_server_types();

        // Only recommended (hel1) prices count: cpx12 is 0.0152/hr there, cheaper
        // than any other recommended location.
        let criteria = ServerTypeCriteria {
            location: ServerTypeLocationCriteria {
                only_recommended: true,
                // Isolate the recommended dimension: the default criteria also
                // exclude unavailable and deprecated locations.
                include_unavailable: true,
                include_deprecated: true,
                ..Default::default()
            },
            ..Default::default()
        };
        let (chosen, location) = criteria.cheapest(types.iter()).unwrap();
        assert_eq!(chosen.name, "cpx12");
        assert_eq!(location, "hel1");
    }

    #[test]
    fn cheapest_architecture() {
        let types = all_server_types();

        // Every cax location is unavailable, so the default criteria leave nothing.
        let arm = ServerTypeCriteria {
            architecture: Some(
                openapi::types::ListServerTypesResponseServerTypesItemArchitecture::Arm,
            ),
            ..Default::default()
        };
        assert!(arm.cheapest(types.iter()).is_none());

        // Opting into unavailable locations makes cax11's fsn1 price win.
        let arm_any = ServerTypeCriteria {
            architecture: Some(
                openapi::types::ListServerTypesResponseServerTypesItemArchitecture::Arm,
            ),
            location: any_location(),
            ..Default::default()
        };
        let (chosen, location) = arm_any.cheapest(types.iter()).unwrap();
        assert_eq!(chosen.name, "cax11");
        assert_eq!(location, "fsn1");
    }

    #[test]
    fn cheapest_dedicated() {
        let types = all_server_types();

        let dedicated = ServerTypeCriteria {
            cpu_type: Some(
                openapi::types::ListServerTypesResponseServerTypesItemCpuType::Dedicated,
            ),
            ..Default::default()
        };
        // ccx13 is the cheapest dedicated type; its cheapest location is hel1 (0.0585).
        let (chosen, location) = dedicated.cheapest(types.iter()).unwrap();
        assert_eq!(chosen.name, "ccx13");
        assert_eq!(location, "hel1");
    }

    #[test]
    fn cheapest_cores_range() {
        let types = all_server_types();

        let criteria = ServerTypeCriteria {
            cores: Some((Bound::Included(32.0), Bound::Included(48.0))),
            ..Default::default()
        };
        // ccx53 (32 cores) at 0.7259/hr beats ccx63 (48 cores) at 1.1618/hr.
        let (chosen, location) = criteria.cheapest(types.iter()).unwrap();
        assert_eq!(chosen.name, "ccx53");
        assert_eq!(location, "hel1");
    }

    #[test]
    fn cheapest_price_bounds() {
        let types = all_server_types();

        // Exactly the 0.0088/hr prices (cpx11, cx23); cax11 at 0.0096 is excluded.
        // Any locations, so cpx11's deprecated 0.0088/hr prices still qualify.
        let included_lower = ServerTypeCriteria {
            price: Some(ServerTypePriceCriteria {
                price_hourly_net: Some((Bound::Included(0.0088), Bound::Excluded(0.0096))),
                ..Default::default()
            }),
            location: any_location(),
            ..Default::default()
        };
        let (chosen, location) = included_lower.cheapest(types.iter()).unwrap();
        assert_eq!(chosen.name, "cpx11");
        assert_eq!(location, "fsn1");

        // Nothing is priced strictly below the 0.0088 minimum.
        let excluded_min = ServerTypeCriteria {
            price: Some(ServerTypePriceCriteria {
                price_hourly_net: Some((Bound::Included(0.0), Bound::Excluded(0.0088))),
                ..Default::default()
            }),
            ..Default::default()
        };
        assert!(excluded_min.cheapest(types.iter()).is_none());

        // No matches and no input both yield None.
        let no_match = ServerTypeCriteria {
            category: Some("nonexistent"),
            ..Default::default()
        };
        assert!(no_match.cheapest(types.iter()).is_none());
        assert!(
            ServerTypeCriteria::default()
                .cheapest(std::iter::empty::<
                    &openapi::types::ListServerTypesResponseServerTypesItem,
                >())
                .is_none()
        );
    }

    // Synthetic edge cases not covered by the fixture snapshot.

    fn synthetic(
        value: serde_json::Value,
    ) -> openapi::types::ListServerTypesResponseServerTypesItem {
        serde_json::from_value(value).expect("synthetic server type should deserialize")
    }

    fn loc(name: &str, available: bool, recommended: bool, deprecated: bool) -> serde_json::Value {
        serde_json::json!({
            "available": available,
            "deprecation": if deprecated {
                serde_json::json!({
                    "announced": "2025-01-01T00:00:00Z",
                    "unavailable_after": "2026-01-01T00:00:00Z",
                })
            } else {
                serde_json::Value::Null
            },
            "id": 1,
            "name": name,
            "recommended": recommended,
        })
    }

    fn price(location: &str, hourly_gross: f64, hourly_net: f64) -> serde_json::Value {
        serde_json::json!({
            "included_traffic": ONE_TIB,
            "location": location,
            "price_hourly": {
                "gross": hourly_gross.to_string(),
                "net": hourly_net.to_string(),
            },
            "price_monthly": {
                "gross": (hourly_gross * 730.0).to_string(),
                "net": (hourly_net * 730.0).to_string(),
            },
            "price_per_tb_traffic": {
                "gross": "1.0",
                "net": "1.0",
            },
        })
    }

    fn item(
        name: &str,
        locations: Vec<serde_json::Value>,
        prices: Vec<serde_json::Value>,
    ) -> serde_json::Value {
        serde_json::json!({
            "architecture": "x86",
            "category": null,
            "cores": 2.0,
            "cpu_type": "shared",
            "description": format!("synthetic {name}"),
            "disk": 40.0,
            "id": 1,
            "locations": locations,
            "memory": 2.0,
            "name": name,
            "prices": prices,
            "storage_type": "local",
        })
    }

    #[test]
    fn synthetic_tie_returns_first_match() {
        let fsn1 = loc("fsn1", true, false, false);
        let types = [
            synthetic(item(
                "aaa",
                vec![fsn1.clone()],
                vec![price("fsn1", 0.01, 0.01)],
            )),
            synthetic(item("bbb", vec![fsn1], vec![price("fsn1", 0.01, 0.01)])),
        ];

        let (chosen, location) = ServerTypeCriteria::default()
            .cheapest(types.iter())
            .unwrap();
        assert_eq!(chosen.name, "aaa"); // min_by keeps the first of equal minima
        assert_eq!(location, "fsn1");
    }

    #[test]
    fn synthetic_cheapest_ranks_by_net_not_gross() {
        let fsn1 = loc("fsn1", true, false, false);
        let types = [
            // Cheaper gross, but more expensive net.
            synthetic(item(
                "gross-cheap",
                vec![fsn1.clone()],
                vec![price("fsn1", 0.01, 0.02)],
            )),
            synthetic(item(
                "net-cheap",
                vec![fsn1],
                vec![price("fsn1", 0.02, 0.015)],
            )),
        ];

        let (chosen, _) = ServerTypeCriteria::default()
            .cheapest(types.iter())
            .unwrap();
        assert_eq!(chosen.name, "net-cheap");
    }

    #[test]
    fn synthetic_network_storage_type() {
        // The fixture snapshot has no network-backed types.
        let mut value = item(
            "net-boot",
            vec![loc("fsn1", true, false, false)],
            vec![price("fsn1", 0.01, 0.01)],
        );
        value["storage_type"] = serde_json::json!("network");
        let server_type = synthetic(value);
        assert_eq!(
            server_type.storage_type,
            openapi::types::ListServerTypesResponseServerTypesItemStorageType::Network
        );

        let network = ServerTypeCriteria {
            storage_type: Some(
                openapi::types::ListServerTypesResponseServerTypesItemStorageType::Network,
            ),
            ..Default::default()
        };
        let local = ServerTypeCriteria {
            storage_type: Some(
                openapi::types::ListServerTypesResponseServerTypesItemStorageType::Local,
            ),
            ..Default::default()
        };
        assert!(network.matches(&server_type));
        assert!(!local.matches(&server_type));
    }

    #[test]
    fn synthetic_location_criteria_defaults_are_exclusive() {
        // No fixture type is deprecated in all of its locations, so build one for
        // each flag: the default location criteria match neither unavailable nor
        // deprecated locations.
        let types = [
            synthetic(item(
                "unavailable",
                vec![loc("fsn1", false, false, false)],
                vec![price("fsn1", 0.01, 0.01)],
            )),
            synthetic(item(
                "deprecated",
                vec![loc("fsn1", true, false, true)],
                vec![price("fsn1", 0.01, 0.01)],
            )),
            synthetic(item(
                "fine",
                vec![loc("fsn1", true, false, false)],
                vec![price("fsn1", 0.01, 0.01)],
            )),
        ];

        let default = ServerTypeCriteria::default();
        assert!(default.matches(&types[2]));
        assert!(!default.matches(&types[0]));
        assert!(!default.matches(&types[1]));
        assert_eq!(default.cheapest(types.iter()).unwrap().0.name, "fine");
        // With only excluded types, nothing is left to choose.
        assert!(default.cheapest(&types[..2]).is_none());

        // Opting back in accepts all three.
        let inclusive = ServerTypeCriteria {
            location: ServerTypeLocationCriteria {
                include_unavailable: true,
                include_deprecated: true,
                ..Default::default()
            },
            ..Default::default()
        };
        assert_eq!(matching_names(&types, &inclusive).len(), 3);
    }

    #[test]
    fn synthetic_price_in_unknown_location() {
        // A price whose location is not among the type's locations.
        let types = [synthetic(item(
            "quirk",
            vec![loc("fsn1", true, false, false)],
            vec![price("nbg1", 0.001, 0.001)],
        ))];

        // Price criteria are always coupled to the location criteria, and a price
        // in an unknown location can never satisfy them.
        let cheap = ServerTypeCriteria {
            price: Some(ServerTypePriceCriteria {
                price_hourly_net: Some((Bound::Unbounded, Bound::Included(0.01))),
                ..Default::default()
            }),
            ..Default::default()
        };
        assert!(!cheap.matches(&types[0]));

        // Without price criteria the type still matches on its known location.
        assert!(ServerTypeCriteria::default().matches(&types[0]));

        // `cheapest` can only report known locations, so the unlocatable price is
        // never chosen, with or without price criteria.
        assert!(cheap.cheapest(types.iter()).is_none());
        assert!(
            ServerTypeCriteria::default()
                .cheapest(types.iter())
                .is_none()
        );
    }

    #[test]
    fn synthetic_unparseable_price_is_infinite() {
        // Unparseable prices become `f64::INFINITY`, so they match no price range
        // and never win `cheapest` against a valid price.
        let mut broken = item(
            "broken",
            vec![loc("fsn1", true, false, false)],
            vec![price("fsn1", 0.01, 0.01)],
        );
        broken["prices"][0]["price_hourly"]["net"] = serde_json::json!("not-a-price");
        let types = [
            synthetic(broken),
            synthetic(item(
                "fine",
                vec![loc("fsn1", true, false, false)],
                vec![price("fsn1", 0.01, 0.01)],
            )),
        ];

        let cheap = ServerTypeCriteria {
            price: Some(ServerTypePriceCriteria {
                price_hourly_net: Some((Bound::Unbounded, Bound::Included(0.01))),
                ..Default::default()
            }),
            ..Default::default()
        };
        assert!(!cheap.matches(&types[0]));

        let (chosen, _) = ServerTypeCriteria::default()
            .cheapest(types.iter())
            .unwrap();
        assert_eq!(chosen.name, "fine");
    }
}
