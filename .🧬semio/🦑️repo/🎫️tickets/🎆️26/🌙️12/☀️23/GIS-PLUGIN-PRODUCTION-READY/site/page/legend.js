(async()=>'LEGEND '+document.body.innerText.match(/[^\n]*·[^\n]*\n[^\n]*(?:highest|m )/g)?.join(' / ').replace(/\n/g,' '))()
