# WGPU Close Loan Path Review

The Source header `close_unexposed_step` charges the prepared bit 16 before calling `cancel_original_unexposed_header_loan`. The latter validates the original Source owner, rejects an exposed cell, qualifies both loan places, requires their prepaid captures, and invokes the publisher cancellation. The one-item, one-byte, one-work-unit scalar observed in context close is consistent with that preparation but does not prove that this branch ran. An error in this path can be an owner, place, prepaid capture, publisher, or publisher cancellation error.

Existing tests cover guarded frame header handback, unexposed guest close, and publisher rollback separately. None reproduces the exact browser Source header state following the example switch. The native browser diagnostic must establish the actual primary cause before selecting a production change and regression.
