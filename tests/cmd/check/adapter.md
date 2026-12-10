# check compares a flow against its adapter

The fake adapter takes every step, and the targets `label` and `point`.

A valid flow:

```console
$ shottie check settings
{
  "ok": true,
  "flow": "settings",
  "adapter": "web"
}

```

A flow with an `id` target and an unknown step has both problems, each
under its step, as the check page shows:

```console
$ shottie check broken
? 1
{
  "ok": false,
  "flow": "broken",
  "adapter": "web",
  "problems": [
    {
      "step": 4,
      "problem": "adapter web does not support the target id",
      "supported": [
        "label",
        "point"
      ]
    },
    {
      "step": 6,
      "problem": "unknown step swipe",
      "supported": [
        "open",
        "tap",
        "type",
        "wait",
        "capture"
      ]
    }
  ]
}

```

A flow whose adapter isn't in the config:

```console
$ shottie check stray
? 1
{
  "ok": false,
  "flow": "stray",
  "adapter": "mobile",
  "problems": [
    {
      "problem": "adapter mobile is not in shottie.yaml",
      "hint": "add mobile under adapters in shottie.yaml"
    }
  ]
}

```
