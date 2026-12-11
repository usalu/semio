# Direct Activation Refusal Review

Both direct utility and tool activation write their register before dispatching to the signed or local program. If dispatch rejects, including a signed unpainted window (`action-catching-up`), the handler returns a refusal without reverting the write. Tool activation also publishes the overlay and introduction completion before dispatch. Retrying the same ID toggles the already-written register back to null. The refused action therefore changes the UI and the retry fails to activate the requested item.

Evidence: `🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🧰️utility-and-tool-activation/🟦️.ts`, `handleSetActiveUtilityAction` and `handleSetActiveToolAction`; signed unpainted refusal in `🏛️ShellHost/🛫️spawned-session/🟢️request-service-operation/🟦️.ts`, `dispatchBrowserActorInvocation`.
