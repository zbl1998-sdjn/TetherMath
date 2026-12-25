/// Loss of a fiber route in dB. `other_db`: connectors, splices, bends and joints together.
pub fn route_loss_db(km: f64, db_per_km: f64, other_db: f64) -> f64 {
    km * db_per_km + other_db
}

/// Optical power left above the receiver sensitivity, in dB.
///
/// ```
/// use tethermath::{link_margin_db, route_loss_db};
/// let loss = route_loss_db(5.0, 0.35, 1.8);
/// assert!((link_margin_db(-9.0, -25.0, loss) - 12.45).abs() < 1e-9);
/// ```
pub fn link_margin_db(tx_dbm: f64, sensitivity_dbm: f64, loss_db: f64) -> f64 {
    tx_dbm - sensitivity_dbm - loss_db
}

/// Longest route in km that still leaves `reserve_db`. Zero when nothing is left.
pub fn link_reach_km(tx_dbm: f64, sensitivity_dbm: f64, db_per_km: f64, other_db: f64, reserve_db: f64) -> f64 {
    if db_per_km <= 0.0 {
        return 0.0;
    }
    (link_margin_db(tx_dbm, sensitivity_dbm, other_db + reserve_db) / db_per_km).max(0.0)
}
