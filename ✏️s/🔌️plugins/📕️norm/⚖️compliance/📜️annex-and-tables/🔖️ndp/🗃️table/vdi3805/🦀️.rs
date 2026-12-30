//! 🗃️ Static NDP rows of vdi3805 generated from `🔣️.json` by the ticket codegen; sorted by id. Edit the JSON, not this file.

use semio_s_plugin_norm_ndp_model::NdpValue::*;
use semio_s_plugin_norm_ndp_model::{c, NdpEntry};

const S0: &str = "VDI 3805 Blatt 2";
const S1: &str = "m3/h";
const S2: &str = "VDI 3805 Blatt 3";
const S3: &str = "VDI 3805 Blatt 6";

/// 📊️ Registered NDPs and table cells of vdi3805.
pub const ROWS: &[NdpEntry] = &[
    c("ndp.vdi3805-1.connection-direction-tolerance", "VDI 3805 Blatt 1", "not known", "tolerance of the length of a connection direction", Number(0.05), "1", "VDI 3805 Blatt 1"),
    c("ndp.vdi3805-2.kvs-curve-tolerance", S0, "not known", "tolerance between curve end and kvs", Number(0.05), "1", S0),
    c("ndp.vdi3805-2.kvs-min.dn10", S0, "not known", "kvs_min, DN 10", Number(0.16), S1, S0),
    c("ndp.vdi3805-2.kvs-min.dn100", S0, "not known", "kvs_min, DN 100", Number(10.0), S1, S0),
    c("ndp.vdi3805-2.kvs-min.dn125", S0, "not known", "kvs_min, DN 125", Number(16.0), S1, S0),
    c("ndp.vdi3805-2.kvs-min.dn15", S0, "not known", "kvs_min, DN 15", Number(0.25), S1, S0),
    c("ndp.vdi3805-2.kvs-min.dn150", S0, "not known", "kvs_min, DN 150", Number(25.0), S1, S0),
    c("ndp.vdi3805-2.kvs-min.dn20", S0, "not known", "kvs_min, DN 20", Number(0.4), S1, S0),
    c("ndp.vdi3805-2.kvs-min.dn200", S0, "not known", "kvs_min, DN 200", Number(40.0), S1, S0),
    c("ndp.vdi3805-2.kvs-min.dn25", S0, "not known", "kvs_min, DN 25", Number(0.63), S1, S0),
    c("ndp.vdi3805-2.kvs-min.dn250", S0, "not known", "kvs_min, DN 250", Number(63.0), S1, S0),
    c("ndp.vdi3805-2.kvs-min.dn300", S0, "not known", "kvs_min, DN 300", Number(100.0), S1, S0),
    c("ndp.vdi3805-2.kvs-min.dn32", S0, "not known", "kvs_min, DN 32", Number(1.0), S1, S0),
    c("ndp.vdi3805-2.kvs-min.dn40", S0, "not known", "kvs_min, DN 40", Number(1.6), S1, S0),
    c("ndp.vdi3805-2.kvs-min.dn50", S0, "not known", "kvs_min, DN 50", Number(2.5), S1, S0),
    c("ndp.vdi3805-2.kvs-min.dn65", S0, "not known", "kvs_min, DN 65", Number(4.0), S1, S0),
    c("ndp.vdi3805-2.kvs-min.dn80", S0, "not known", "kvs_min, DN 80", Number(6.3), S1, S0),
    c("ndp.vdi3805-3.flow-temperature-max", S2, "not known", "theta_flow,max", Number(110.0), "degC", S2),
    c("ndp.vdi3805-3.flow-temperature-min", S2, "not known", "theta_flow,min", Number(30.0), "degC", S2),
    c("ndp.vdi3805-3.return-temperature-min", S2, "not known", "theta_return,min", Number(5.0), "degC", S2),
    c("ndp.vdi3805-6.heat-exponent-max", S3, "not known", "n_max", Number(1.5), "1", S3),
    c("ndp.vdi3805-6.heat-exponent-min", S3, "not known", "n_min", Number(1.1), "1", S3),
];
