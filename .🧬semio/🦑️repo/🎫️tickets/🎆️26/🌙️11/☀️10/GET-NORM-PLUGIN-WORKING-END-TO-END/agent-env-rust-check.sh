cd /Users/ueli/Documents/semio
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️10/GET-NORM-PLUGIN-WORKING-END-TO-END/🗑️generated"
repo cargo --store=shared --configuration=prototype -- test -p semio-framework-agent-sessions-tests > $T/agent-env-test.out 2>&1; echo "exit=$?" >> $T/agent-env-test.out
repo cargo --store=shared --configuration=prototype -- check -p semio-framework-repo-cli > $T/agent-env-check.out 2>&1; echo "exit=$?" >> $T/agent-env-check.out
