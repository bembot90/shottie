# init leaves a config alone

Where `shottie.yaml` is already there, `init` refuses and changes nothing.

```console
$ shottie init
? 1
{
  "ok": false,
  "problems": [
    {
      "problem": "shottie.yaml already exists here"
    }
  ]
}

```
