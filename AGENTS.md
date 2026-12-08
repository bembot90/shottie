Kind: maintainable
Figma: https://www.figma.com/design/KOX3tKDhFAENPMMurhBrcD/shottie

# The project

Shottie is a command-line tool that captures screenshots of an app's
screens and states, built for AI agents to use at a developer's request.
It reads flow files, hands each flow to an adapter that drives the app,
and writes the images to a folder. The CLI is built in Rust; adapters
are separate programs, in any language. What it is and for whom lives in
`brain/prd/seed.md`; how it is set up and run, in `README.md`. How work
is done is the shared process, loaded in every session.
