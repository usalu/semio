# BCF Markup Pages

Private stage zdw-bcf-markup-pages is based on zdv-house-markup-driver. Its IFC preimage is 179717f02d259186eada8a3553de94bf451e1c9c037ecf5ef6060882ba3f19de and postimage is 45d0d8e77a460b3508673f072a37371ab82c0dbfae98814779c645c198866677. The editor test preimage is 6a106a40266bd542fccb2b1ce9c6ae2f839a43a2a0e6308282f52979364c8ac9 and postimage is e77ee5ca1334f3d966250e1f88c28e8527c1f563e870cb7a61849a7f23536c28.

OriginalBcfPagedMarkup accepts a fresh issued markup driver, copies one prepared byte into funded PagedList backing and records acceptance before committing the source, preserving the byte on denied commit. It retains the markup owner for viewpoint transfer, delegates comment retirement under the original context, transfers the complete page list, and retires retained pages and markup on close. It follows the existing paged-version logic; the two implementations have not yet been consolidated.

The staged regression compares every paged byte to the existing full markup driver and its warm package comparison, checks foreign graph/read rejection, denied body transfer, comment retirement, viewpoint handoff, and cancellation after page acceptance with zero work at commit. No compiler or test was run under the current resource restriction. ZIP, mounted BCF output and independent parsing remain unproven for this stage.
