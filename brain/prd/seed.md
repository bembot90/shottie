# shottie

Shottie captures screenshots of an app's screens and states from the
running app, so a team has a current record of what was actually built.
Mockups go stale the moment a screen is implemented, and a screenshot an
agent takes by hand can't be taken again the same way. With shottie, how
to reach each screen and state is written down once, as a flow, and
replayed whenever the record needs refreshing. It is built for AI agents
to use at a developer's request, and it works with whatever tool a
project already uses to drive its app.

## Who it is for

Developers who build apps with AI agents and want a record of every
screen, menu and dialog of their app: to look back at when designing
something new, and to show a new team member what the product is. The
agent is the one who uses shottie directly: it writes the flows with the
developer's input, runs them and reads the results. Today these
developers either have no such record, or have screenshots nobody can
reproduce.

## What it does

- Reads flow files, each a list of steps that reaches screens and states
  of the app and says where to capture.
- Checks a flow against the adapter it names, and tells the agent how to
  put it right.
- Runs flows through adapters, which drive the app, and writes the
  images to a folder.
- Documents the flow format and the adapter contract, so an agent can
  write flows and build an adapter for any project.
- Ships adapters for the drivers most projects use.

## Principles

- **Built for agents, readable by people.** An agent gets JSON from
  every command, and no command ever asks a question. A person who runs
  the same command in a terminal gets the same result in plain words.
- **It drives and captures, nothing else.** Putting the app in a state,
  and what happens to the images afterwards, belong to the workflow
  around it.
- **Any driver, through an adapter.** A bespoke adapter is the normal
  case, not the exception, so the contract stays small enough for an
  agent to build one from the reference alone.
- **Thin.** It never does a driver's job: finding elements, tapping and
  waiting stay in the driver.

## What success looks like

- Thousands of developers use shottie on their projects to keep a live,
  up-to-date reference of what their app looks like in production.

## Non-goals

- Sending the images anywhere, such as a design file: they land in a
  folder.
- Setting up app data or server responses.
- Finding an app's screens without being told.
- Comparing images or testing for visual changes.
- One flow that runs on several adapters.
