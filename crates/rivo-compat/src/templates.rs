// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) Praneeth Reddy
//! Built-in local Starter Template Gallery (zero network access).

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TemplateKind {
    Document,
    Spreadsheet,
    Presentation,
}

#[derive(Clone, Debug)]
pub struct StarterTemplate {
    pub id: &'static str,
    pub title: &'static str,
    pub kind: TemplateKind,
    pub description: &'static str,
    pub suggested_extension: &'static str,
    pub content: &'static str,
}

pub fn all_templates() -> &'static [StarterTemplate] {
    &[
        StarterTemplate {
            id: "ats-tech-resume",
            title: "ATS-Friendly Tech Resume",
            kind: TemplateKind::Document,
            description: "Single-column Swiss-grid engineering resume engineered for clean ATS parsing.",
            suggested_extension: "docx",
            content: "# FULL NAME\nSoftware Engineer | City, Country | email@example.com | github.com/username\n\n## SUMMARY\nSystems & full-stack engineer focused on high-performance tooling and reliable distributed software.\n\n## EXPERIENCE\n### Role Title — Company Name (YYYY – Present)\n- Engineered X resulting in Y% latency reduction.\n- Led migration of Z across N production services.\n\n## SKILLS\nLanguages: Rust, TypeScript, Python, SQL\nSystems: Linux, WebAssembly, Docker, CI/CD\n\n## EDUCATION\nDegree — University Name (YYYY)\n",
        },
        StarterTemplate {
            id: "ieee-tech-report",
            title: "IEEE Technical Report",
            kind: TemplateKind::Document,
            description: "Structured engineering paper with Abstract, Methodology, Benchmarks, and References.",
            suggested_extension: "docx",
            content: "# Title of Technical Report\nAuthor Name — Organization\n\n## Abstract\nConcise summary of the engineering problem, approach, and measured outcomes.\n\n## 1. Introduction\nContext, motivation, and scope of the system.\n\n## 2. Architecture & Methodology\nKey invariants, data structures, and compatibility guarantees.\n\n## 3. Evaluation\nBenchmark methodology, dataset sizes, and quantitative results.\n\n## 4. Conclusion\nSummary of findings and future work.\n\n## References\n[1] Standard reference placeholder.\n",
        },
        StarterTemplate {
            id: "project-budget-tracker",
            title: "Project Budget Tracker",
            kind: TemplateKind::Spreadsheet,
            description: "Category-grouped budget vs. actual tracker with variance columns ready for Excel/Sheets.",
            suggested_extension: "csv",
            content: "Category,Item,Owner,Budget_USD,Actual_USD,Variance_USD,Status\nInfrastructure,Cloud Compute,Ops,2500.00,2180.50,319.50,Under Budget\nTooling,CI Runners,Platform,600.00,590.00,10.00,On Track\nDesign,Typography & Assets,Design,400.00,400.00,0.00,On Track\nContingency,Reserve Buffer,PM,1000.00,250.00,750.00,Under Budget\n",
        },
        StarterTemplate {
            id: "minimalist-pitch-deck",
            title: "Minimalist Pitch Deck",
            kind: TemplateKind::Presentation,
            description: "10-slide European-minimalist investor & product narrative outline.",
            suggested_extension: "pptx",
            content: "---\n# Slide 1: Title\nProduct Name — One-line precision value proposition\n---\n# Slide 2: Problem\nWhat breaks today, and why existing tools fall short.\n---\n# Slide 3: Solution\nHow our architecture eliminates the root cause.\n---\n# Slide 4: Product Demo\nThree core workflows that prove immediate value.\n---\n# Slide 5: Architecture\nSpeed, security, and cross-platform guarantees.\n---\n# Slide 6: Market\nBottom-up sizing and target customer segments.\n---\n# Slide 7: Traction\nMeasured metrics, retention, and customer feedback.\n---\n# Slide 8: Business Model\nClear unit economics and expansion levers.\n---\n# Slide 9: Roadmap\nNext 12 months of concrete milestones.\n---\n# Slide 10: Team & Ask\nFounders, advisors, and next steps.\n",
        },
    ]
}
