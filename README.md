# sd-ready-watch
> [!CAUTION]
> 100% AI generated

Helper to run daemons as systemd notify services
```
sd-ready-watch <regex> <command> [args...]
```
Run `command` and if `regex` matches stdout/stderr notifies systemd, e.g. :
```
[Service]
Type=notify
ExecStart=/usr/local/bin/sd-ready-watch 'Starting up server gossip' /usr/sbin/cassandra -f
TimeoutStartSec=90
```
