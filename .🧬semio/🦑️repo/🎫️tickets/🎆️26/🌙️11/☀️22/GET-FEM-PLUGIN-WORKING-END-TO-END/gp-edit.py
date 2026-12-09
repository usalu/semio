import sys,re
path=sys.argv[1]; dim=sys.argv[2]
s=open(path,encoding='utf-8').read()
inst='instance_id'
def sub(old,new,count=1):
    global s
    assert s.count(old)==count,(old,s.count(old))
    s=s.replace(old,new)
# maintenance demands
sub("""    fn mounted_job_maintenance_demands(instance_id: u32, body: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        if PARKED_PREVIEWS.with_borrow(|parked| parked.pending(instance_id)) {
            return PARKED_PREVIEWS.with_borrow(|parked| parked.demands(instance_id, body));""","""    fn mounted_job_maintenance_demands(instance_id: u32, body: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        if PARKED_PREVIEWS.with_borrow(|parked| parked.pending(instance_id)) {
            return PARKED_PREVIEWS.with_borrow(|parked| parked.demands(instance_id, false, body));""")
sub("""    fn mounted_job_close_demands(instance_id: u32, body: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        if PARKED_PREVIEWS.with_borrow(|parked| parked.pending(instance_id)) {
            return PARKED_PREVIEWS.with_borrow(|parked| parked.demands(instance_id, body));""","""    fn mounted_job_close_demands(instance_id: u32, body: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        if PARKED_PREVIEWS.with_borrow(|parked| parked.holds(instance_id)) {
            return PARKED_PREVIEWS.with_borrow(|parked| parked.demands(instance_id, true, body));""")
sub("""    fn mounted_job_maintenance_step(instance_id: u32,cx:&mut semio_framework_job::StepContext<'_>,grant: semio_framework_value::RetainedCloneGrant) -> Result<semio_plugin::PluginLifecycleStep,semio_plugin::PluginLifecycleFailure> {
        if PARKED_PREVIEWS.with_borrow(|parked| parked.pending(instance_id)) {
            return PARKED_PREVIEWS.with_borrow_mut(|parked| parked.step(instance_id, cx, grant));""","""    fn mounted_job_maintenance_step(instance_id: u32,cx:&mut semio_framework_job::StepContext<'_>,grant: semio_framework_value::RetainedCloneGrant) -> Result<semio_plugin::PluginLifecycleStep,semio_plugin::PluginLifecycleFailure> {
        if PARKED_PREVIEWS.with_borrow(|parked| parked.pending(instance_id)) {
            return PARKED_PREVIEWS.with_borrow_mut(|parked| parked.step(instance_id, false, cx, grant));""")
sub("""    fn mounted_job_close_step(instance_id: u32,cx:&mut semio_framework_job::StepContext<'_>,grant: semio_framework_value::RetainedCloneGrant) -> Result<semio_plugin::PluginLifecycleStep,semio_plugin::PluginLifecycleFailure> {
        if PARKED_PREVIEWS.with_borrow(|parked| parked.pending(instance_id)) {
            return PARKED_PREVIEWS.with_borrow_mut(|parked| parked.step(instance_id, cx, grant));""","""    fn mounted_job_close_step(instance_id: u32,cx:&mut semio_framework_job::StepContext<'_>,grant: semio_framework_value::RetainedCloneGrant) -> Result<semio_plugin::PluginLifecycleStep,semio_plugin::PluginLifecycleFailure> {
        if PARKED_PREVIEWS.with_borrow(|parked| parked.holds(instance_id)) {
            return PARKED_PREVIEWS.with_borrow_mut(|parked| parked.step(instance_id, true, cx, grant));""")
sub("!PARKED_PREVIEWS.with_borrow(|parked| parked.pending(instance_id)) &&","!PARKED_PREVIEWS.with_borrow(|parked| parked.holds(instance_id)) &&")
open(path,'w',encoding='utf-8').write(s)
