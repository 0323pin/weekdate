# weekbar

A tiny macOS menu bar app that shows the ISO week number, weekday and date in Swedish, e.g. `v49 ons dec 02`. It is the macOS equivalent of:

```sh
LC_TIME=sv_SE.UTF-8 date +'v%V %a %b %d'
```

Use it together with the system clock (time only): **System Settings → Menu Bar → Clock Options**, turn off the date and day of the week.
