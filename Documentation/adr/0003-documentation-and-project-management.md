# ADR-0003: Documentation and project management

- **Status:** Reviewed
- **Date:** 2026-12-03
- **Deciders:** Augustin Point (solo dev)

## Context

A 10-year solo project fails more often from disorganization and lost context than from
technical difficulty. Tooling must be minimal so that managing it never competes with
building the project, while decisions and learned knowledge must survive a decade.

## Decision drivers

- Minimal tooling; nothing that becomes a chore.
- Documents must be findable, modifiable, and future-proof (no vendor lock-in).
- Learning is a primary goal; knowledge must be captured durably.
- Solo dev: process must work even with months of inactivity.

## Decision

1. **Devlog** (`devlog.md`, project root): chronological entries, one per week plus one
   per milestone. Standard entry structure (Status / What I did / What I learned /
   Decisions / Problems / Next steps).
2. **Architecture Decision Records** (`docs/adr/`, MADR-style Markdown, numbered):
   every significant decision gets an ADR. The devlog references ADRs; it never
   replaces them.
3. **Personal Knowledge (Vibe/Mistral)**: durable learned knowledge (one file per topic)
   is stored and updated in Vibe Personal Knowledge, and **backed up locally on a
   regular basis** (at least monthly, alongside milestone tags).
4. **Roadmap** (`roadmap.md`, project root): milestones and phases; generated next
   (to be created), updated quarterly. This is the entirety of project management —
   no separate task tracker unless it proves necessary.
5. **Git**: local repository; small, frequent commits; push regularly (remote backup);
   well-organized branches (short-lived feature branches, `main` stays playable) and
   tags for milestones (`milestone/NNNN-name`).
6. **Bibliography** (`Bibliography/`): curated references (tutorials, papers, repos,
   websites) with a date and a one-line "why this matters" note per entry.

## Considered options

- Notion/Confluence: rejected (cloud lock-in, heavyweight for a solo repo).
- Obsidian: optional viewer for the Markdown files; files themselves stay plain
  Markdown in the repo, so the tool can change without touching content.
- GitHub Issues as task tracker: allowed as a ceiling if the roadmap file ever
  becomes insufficient; not a starting dependency.

## Consequences

- Everything is plain text, git-versioned, and portable.
- Discipline required: the devlog entry happens weekly regardless of mood; the backup
  is tied to milestone tags so it cannot be forgotten indefinitely.

## Links

- ADR-0001 (engine/languages), ADR-0002 (terrain)
