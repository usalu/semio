O=${0:A:h}; W=$HOME/.local/share/semio/trial-59-41; mkdir -p $W/box $W/outside; /bin/sleep 90 & Z=$!
/usr/bin/python3 -I -c "
import socket,time
s=socket.socket();s.bind(('127.0.0.1',47912));s.listen(1);time.sleep(60)" & Y=$!
sleep 1; $O/box.sh /usr/bin/python3 -I $O/probe.py $W/box $W/outside $Z 47910 47912 $HOME "$O"; echo "exit $?"
kill -0 $Z 2>/dev/null && echo "outside process untouched"; kill $Z $Y 2>/dev/null; echo "files outside: $(ls -A $W/outside | wc -l)"
TRIAL_LIMIT=3 $O/box.sh /bin/sh -c '/bin/sleep 50 & /bin/sleep 51'; echo "limit exit $?"; sleep 1; pgrep -fl '/bin/sleep 5[01]' || echo "own group ended completely"
