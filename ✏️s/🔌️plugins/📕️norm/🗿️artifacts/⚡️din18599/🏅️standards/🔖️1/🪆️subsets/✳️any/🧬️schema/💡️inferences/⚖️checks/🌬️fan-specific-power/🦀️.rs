//! 🌬️ Specific fan power from electric power and delivered airflow. https://www.dena.de/fileadmin/dena/Publikationen/PDFs/2023/LEITFADEN_ENERGETISCHE_GEBAEUDEBILANZIERUNG_NACH_DIN_V_18599.pdf

/// 📐️ Returns W/(m³/s), numerically Pa, only for a finite nonnegative power and finite positive airflow.
pub fn specific_fan_power(fan_power_w:f64, airflow_m3_h:f64)->Option<f64>{
    if !fan_power_w.is_finite()||fan_power_w<0.0||!airflow_m3_h.is_finite()||airflow_m3_h<=0.0{return None;}
    if fan_power_w==0.0{return Some(0.0);}
    let flow_s=airflow_m3_h/3600.0;
    let value=if flow_s==0.0{fan_power_w/airflow_m3_h*3600.0}else{fan_power_w/flow_s};
    value.is_finite().then_some(value)
}
