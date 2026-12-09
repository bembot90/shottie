# run runs flows on their adapter

One valid flow: its images are under `captures/settings/`, and the fake
adapter keeps what it was handed beside them, as `input.json`, which
matches the adapter-contract page.

```console
$ shottie run settings
{
  "ok": true,
  "flows": [
    {
      "flow": "settings",
      "adapter": "web",
      "ok": true,
      "captures": [
        "captures/settings/delete-dialog.png",
        "captures/settings/delete-confirmed.png"
      ]
    }
  ]
}

```

Two flows, the second tapping `missing` at step 4: the first passes, the
second stops at that step and keeps the image it captured before.

```console
$ shottie run settings inbox
? 1
{
  "ok": false,
  "flows": [
    {
      "flow": "settings",
      "adapter": "web",
      "ok": true,
      "captures": [
        "captures/settings/delete-dialog.png",
        "captures/settings/delete-confirmed.png"
      ]
    },
    {
      "flow": "inbox",
      "adapter": "web",
      "ok": false,
      "captures": [
        "captures/inbox/list.png"
      ],
      "problems": [
        {
          "step": 4,
          "problem": "no element with label missing"
        }
      ]
    }
  ]
}

```

With `--output`, the images go under that folder instead.

```console
$ shottie run --output elsewhere settings
{
  "ok": true,
  "flows": [
    {
      "flow": "settings",
      "adapter": "web",
      "ok": true,
      "captures": [
        "elsewhere/settings/delete-dialog.png",
        "elsewhere/settings/delete-confirmed.png"
      ]
    }
  ]
}

```

A flow that fails its check is not run.

```console
$ shottie run broken
? 1
{
  "ok": false,
  "flows": [
    {
      "flow": "broken",
      "adapter": "web",
      "ok": false,
      "captures": [],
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
  ]
}

```

An adapter whose answer to run isn't JSON:

```console
$ shottie run junk
? 1
{
  "ok": false,
  "flows": [
    {
      "flow": "junk",
      "adapter": "garbage",
      "ok": false,
      "captures": [],
      "problems": [
        {
          "problem": "adapter garbage gave no usable answer to run: the fake adapter answers in riddles"
        }
      ]
    }
  ]
}

```

An adapter that says it captured an image but wrote none:

```console
$ shottie run blank
? 1
{
  "ok": false,
  "flows": [
    {
      "flow": "blank",
      "adapter": "no-image",
      "ok": false,
      "captures": [],
      "problems": [
        {
          "step": 2,
          "problem": "the adapter said it captured empty but wrote no image"
        }
      ]
    }
  ]
}

```
