# Natural file cancellation before lane admission

The mounted natural-source runtime used to try to acquire the instance command lane even when cancellation arrived during temporary instance creation. A live action whose caller had already canceled behaved the same way. Waiting for the lane could therefore delay cleanup or surface a lane error in place of cancellation.

The shared transfer entry now checks the existing abort signal before it requests the lane. The surrounding open path retires a newly created instance exactly once, while an action on an existing instance leaves that existing instance in place. The normal transfer and its acknowledged publication state machine are unchanged.

Both language-neutral regressions entered the lane on the old runtime in `20270101T073915478Z-38011-3hp75j`. Both passed against the mounted implementation in `20270101T073926849Z-39215-t5drix`, including exact abort-reason identity. Independent SQLite confirmed new-instance versus existing-instance custody in `20270101T073926815Z-39216-zhn3pb`. Runtime and permanent test TypeScript syntax passed in `20270101T074016508Z-44639-0zaxgu`. The App channel 29 source check passed in `20270101T074016508Z-44634-ty7qls`. The real browser scenario and cancellation during actual parsing remain pending.
