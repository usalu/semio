import sys,os,pathlib,subprocess,secrets,tempfile,time,json
generated=pathlib.Path(__file__).parent/'🗑️generated'
binary=generated/sys.argv[1]/'debug/semio'
with tempfile.TemporaryDirectory(dir=generated) as folder:
    base=pathlib.Path(folder)
    now=int(time.time()*1000)
    for index,age in [(91,0),(92,500000),(93,0)]:
        origin=f'g9-m{index}'
        path=base/'v1'/'origins'/origin
        path.mkdir(parents=True)
        report={'version':1,'origin':origin if index!=93 else 'g9-m99','atMs':now-age,'activity':[
            {'kind':'prompt','tool':'codex','taskId':'fixture','prompt':'omit-private-fields'},
            {'kind':'building','tool':'rustc','pid':404,'project':'semio_framework_repo_dashboard'},
            {'kind':'editing','tool':'codex','taskId':'fixture','project':'semio-framework-repo-dashboard'}]}
        (path/'worker-activity.json').write_text(json.dumps(report))
    config=base/'config.json'
    config.write_text(json.dumps({'id':'hub','projects':{}}))
    env=dict(os.environ,SEMIO_DASHBOARD_CONFIG=str(config),SEMIO_DASHBOARD_TOKEN=secrets.token_hex(24),SEMIO_DASHBOARD_DATA=str(base/'hub'),SEMIO_FLEET_STORE_ROOT=folder)
    proc=subprocess.Popen([binary,'web','127.0.0.1:7821'],env=env,stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL)
    try:
        time.sleep(3)
        assert proc.poll() is None
        raw=subprocess.check_output([binary,'cli','codebase'],env=dict(env,SEMIO_DASHBOARD_URL='http://127.0.0.1:7821'),stderr=subprocess.DEVNULL,timeout=44)
        assert b'omit-private-fields' not in raw
        snapshot=json.loads(raw)
        nodes={row['id']:row for row in snapshot['nodes']}
        assert {job['kind'] for job in nodes['g9-m91']['activity']}=={'prompt','building','editing'}
        assert not nodes['g9-m92']['activity'] and not nodes['g9-m93']['activity']
        assert nodes['g9-m91']['activity'][1]['project']=='@semio-tech/repo-dashboard-rs'
        assert any(row['id']=='@semio-tech/repo-dashboard-rs' and row['status']=='running' for row in snapshot['dag'])
        assert any(row['node']=='g9-m91' and row['state']=='running' for row in snapshot['builds']['runs'])
        print('Store-to-CLI verified for prompts, editing, compilation, expiry, foreign-origin rejection and privacy')
    finally:
        proc.terminate()
        proc.wait(timeout=15)
