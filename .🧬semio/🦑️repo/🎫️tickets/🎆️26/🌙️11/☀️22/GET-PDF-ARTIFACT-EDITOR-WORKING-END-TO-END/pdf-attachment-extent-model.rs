fn attachment_lift_extent(scratch: usize, growth: usize, reachable: usize) -> Option<usize> {
    reachable
        .checked_add(std::mem::size_of::<PdfAdmittedStreamRole>())?
        .checked_add(std::mem::size_of::<PdfGraphIdentity>())?
        .checked_mul(4)?
        .checked_add(scratch)?
        .checked_add(growth)
}
