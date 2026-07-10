pub mod models;

use oxirast_core::{mount_to_body, render_vnode, VNode};
use oxirast_parser::rsx;
use crate::models::Project;

pub struct ProjectCardProps {
    pub project: Project,
}

#[allow(non_snake_case)]
pub fn ProjectCard(props: ProjectCardProps) -> VNode {
    // We join the string vector with dots for clean presentation styling
    let stack_string = props.project.tech_stack.join(" • ");

    rsx!(
        <div class="p-6 bg-zinc-900 border border-zinc-800 rounded-xl hover:border-orange-500 transition-all duration-300 group shadow-lg hover:-translate-y-1">
            <h3 class="text-2xl font-bold text-white mb-2 group-hover:text-orange-400 transition-colors">
                {props.project.title}
            </h3>
            
            <p class="text-zinc-400 mb-6 min-h-[3rem]">
                {props.project.description}
            </p>
            
            <div class="text-sm text-zinc-500 font-mono mb-6">
                {stack_string}
            </div>
            
            <a href={props.project.link} target="_blank" class="inline-block px-4 py-2 bg-orange-500 hover:bg-orange-600 text-white rounded-lg font-bold transition-all w-full text-center">
                "View Project"
            </a>
        </div>
    )
}

#[allow(non_snake_case)]
pub fn App() -> VNode {
    // Your structured portfolio items
    let projects = vec![
        Project {
            id: 1,
            title: "Arcadia OS".to_string(),
            description: "A Web3-native operating system prioritizing core infrastructure and built-in trust protocols.".to_string(),
            tech_stack: vec!["Rust".to_string(), "Solana".to_string(), "Wasm".to_string()],
            link: "https://github.com".to_string(),
        },
        Project {
            id: 2,
            title: "Vyron Trust".to_string(),
            description: "A digital verification platform providing cybersecurity infrastructure for modern businesses.".to_string(),
            tech_stack: vec!["FastAPI".to_string(), "Zero-Knowledge".to_string()],
            link: "https://github.com".to_string(),
        },
        Project {
            id: 3,
            title: "P2P Energy Swap".to_string(),
            description: "A decentralized green energy sharing platform allowing peer-to-peer grid transactions.".to_string(),
            tech_stack: vec!["Solana".to_string(), "React".to_string(), "Python".to_string()],
            link: "https://mkportifolio.netlify.app".to_string(),
        },
    ];

    // THE CORE MECHANIC: Pure Rust DOM Tree Assembly
    // We instantiate an empty div element matching Tailwind's multi-column grid layout specs
    let mut grid_container = VNode::element("div")
        .attr("class", "grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-8 max-w-6xl mx-auto w-full px-4");

    // Rust iterators are strict—we securely iterate over the data and append child structures
    for p in projects {
        let card_vnode = ProjectCard(ProjectCardProps { project: p });
        grid_container = grid_container.child(card_vnode);
    }

    // Static Header Segment using user-friendly rsx! sugar
    let header = rsx!(
        <div class="text-center mb-16 pt-12">
            <h1 class="text-5xl font-black text-transparent bg-clip-text bg-gradient-to-r from-orange-500 to-red-500 mb-4 tracking-tight">
                "Michael Kinuthia"
            </h1>
            <p class="text-xl text-zinc-400 font-medium">"Systems Architecture & Web3 Engineering"</p>
        </div>
    );

    // Assembling the root tree structure
    VNode::element("div")
        .attr("class", "min-h-screen bg-zinc-950 text-white pb-24")
        .child(header)
        .child(grid_container.build())
        .build()
}

#[wasm_bindgen::prelude::wasm_bindgen(start)]
pub fn main() {
    mount_to_body(&render_vnode(&App()));
}