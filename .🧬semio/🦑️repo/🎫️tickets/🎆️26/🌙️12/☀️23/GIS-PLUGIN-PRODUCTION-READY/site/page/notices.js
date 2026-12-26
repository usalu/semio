(async()=>'NOTICES '+[...document.querySelectorAll('[role=alert],[role=status]')].map(e=>e.textContent.trim()).filter(Boolean).join(' / '))()
