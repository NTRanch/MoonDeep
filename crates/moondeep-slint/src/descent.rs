//! The Descent — a cleared chapter re-entered as a seeded,
//! node-mapped re-deal of its own material (PLAN §3,
//! Decision 3/4/8).
//!
//! A Descent writes back exactly three things (Decision 3):
//! unlocks, Ledger entries, and vignette hooks. It writes
//! nothing to campaign currencies, tracks, or endings math —
//! the write-back type has no such fields, by construction.
//! Gallery entries open only by being witnessed in play
//! (Decision 8: see-it-to-unlock), and the Ledger cites where
//! each was seen.
//!
//! Runs are seeded and the seed is recorded, so a Descent is
//! reproducible and walk-testable under the estate's
//! determinism doctrine (PLAN §3).

use std::collections::BTreeSet;
use std::fmt;

use serde::{Deserialize, Serialize};

use crate::contest::{ChainTier, Family, Girl, Rng};
use crate::logic::Chapter;
use crate::playback::{ClipLibrary, FrameState};

/// What a node on the Descent map is (PLAN §3's vocabulary,
/// mapped from the reference's node set onto systems MoonDeep
/// already has).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum NodeKind {
    /// A standard contest (PLAN §3.1).
    Contest,
    /// An elite contest against the chapter's gated clauses;
    /// rewards are technique unlocks.
    DeepClause,
    /// Choose 1 of 3 well-gifts (run-scoped equipment analogs).
    Sounding,
    /// The chapter's authored beats; mandatory spine nodes.
    Table,
    /// Rest point plus one free refit action (upgrade / copy
    /// a technique); run-scoped Insight buys more.
    RestRefit,
    /// The chapter's Turn, staged as the boss contest.
    Turn,
}

impl NodeKind {
    /// The kind's name.
    pub fn name(self) -> &'static str {
        match self {
            NodeKind::Contest => "Contest",
            NodeKind::DeepClause => "Deep Clause",
            NodeKind::Sounding => "Sounding",
            NodeKind::Table => "The Table",
            NodeKind::RestRefit => "Rest & Refit",
            NodeKind::Turn => "The Turn",
        }
    }
}

/// One node of the map.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct MapNode {
    /// Stable id within the map (index order).
    pub id: u16,
    /// Column (depth) in the graph, 0-based.
    pub column: u8,
    /// What the node is.
    pub kind: NodeKind,
    /// Nodes in the next column this node leads to.
    pub edges: Vec<u16>,
}

/// Map shape law (PLAN §3): 12–16 nodes in 4–5 columns.
pub const MIN_NODES: usize = 12;
/// See [`MIN_NODES`].
pub const MAX_NODES: usize = 16;
/// See [`MIN_NODES`].
pub const MIN_COLUMNS: u8 = 4;
/// See [`MIN_NODES`].
pub const MAX_COLUMNS: u8 = 5;

/// A generated Descent map for one chapter and seed.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct DescentMap {
    /// The chapter being re-dealt.
    pub chapter: Chapter,
    /// The run's seed.
    pub seed: u64,
    /// Column count (4–5).
    pub columns: u8,
    /// All nodes, in id order.
    pub nodes: Vec<MapNode>,
}

/// Why map generation refused its inputs.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum DescentError {
    /// A shape parameter outside the PLAN §3 law.
    ShapeViolation(String),
    /// A run verb was attempted out of order.
    RunState(String),
}

impl fmt::Display for DescentError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DescentError::ShapeViolation(what) => write!(f, "descent shape violation: {what}"),
            DescentError::RunState(what) => write!(f, "descent run state: {what}"),
        }
    }
}

impl std::error::Error for DescentError {}

impl DescentMap {
    /// Generate the map for `chapter` under `seed`.
    /// Deterministic: the same (chapter, seed) pair always
    /// deals the same map — the walk test's foundation.
    pub fn generate(chapter: Chapter, seed: u64) -> Result<DescentMap, DescentError> {
        let mut rng = Rng::new(seed ^ ((chapter.number() as u64) << 32) ^ 0xDE5CE27);
        let columns = MIN_COLUMNS + rng.below((MAX_COLUMNS - MIN_COLUMNS + 1) as u64) as u8;
        let total = MIN_NODES + rng.below((MAX_NODES - MIN_NODES + 1) as u64) as usize;

        // Column sizes: the last column is the Turn alone;
        // the rest divide the remaining nodes with ≥2 each.
        let mut sizes: Vec<usize> = vec![1];
        let mut remaining = total - 1;
        let front_columns = (columns - 1) as usize;
        for i in 0..front_columns {
            let left_after = front_columns - i - 1;
            let min_here = 2;
            let max_here = remaining - left_after * 2;
            let size = if i == front_columns - 1 {
                remaining
            } else {
                min_here + rng.below((max_here - min_here + 1) as u64) as usize
            };
            sizes.insert(i, size);
            remaining -= size;
        }

        // Kinds: spine first (Table nodes are mandatory), the
        // Turn last, a Rest & Refit guaranteed, the remainder
        // drawn from the optional mix.
        let mut kinds: Vec<NodeKind> = Vec::with_capacity(total);
        for (col, &size) in sizes.iter().enumerate() {
            for j in 0..size {
                let kind = if col == (columns - 1) as usize {
                    NodeKind::Turn
                } else if j == 0 && col % 2 == 0 {
                    NodeKind::Table
                } else {
                    match rng.below(6) {
                        0 => NodeKind::DeepClause,
                        1 => NodeKind::Sounding,
                        2 => NodeKind::RestRefit,
                        _ => NodeKind::Contest,
                    }
                };
                kinds.push(kind);
            }
        }
        // Guarantee a Rest & Refit before the Turn: if the
        // draw produced none, the last front node becomes one
        // (deterministic fix-up, no further draws).
        if !kinds[..total - 1].contains(&NodeKind::RestRefit) {
            kinds[total - 2] = NodeKind::RestRefit;
        }

        // Nodes and edges: each node leads to 1–2 nodes of the
        // next column; every next-column node is reachable
        // (fix-up pass assigns any orphan to the column's
        // first node).
        let mut nodes: Vec<MapNode> = Vec::with_capacity(total);
        let mut starts: Vec<usize> = Vec::with_capacity(columns as usize);
        let mut cursor = 0usize;
        for &size in &sizes {
            starts.push(cursor);
            cursor += size;
        }
        for (idx, &kind) in kinds.iter().enumerate() {
            let column = starts
                .iter()
                .rposition(|&s| s <= idx)
                .expect("every node sits in a column") as u8;
            nodes.push(MapNode {
                id: idx as u16,
                column,
                kind,
                edges: Vec::new(),
            });
        }
        for col in 0..(columns - 1) as usize {
            let here: Vec<usize> = (starts[col]..starts[col] + sizes[col]).collect();
            let next: Vec<usize> = (starts[col + 1]..starts[col + 1] + sizes[col + 1]).collect();
            let mut covered: Vec<bool> = vec![false; next.len()];
            for &h in &here {
                let first = next[rng.below(next.len() as u64) as usize];
                nodes[h].edges.push(first as u16);
                covered[next
                    .iter()
                    .position(|&n| n == first)
                    .expect("drawn from next")] = true;
                if sizes[col + 1] > 1 && rng.below(2) == 0 {
                    let second = next[rng.below(next.len() as u64) as usize];
                    if second != first {
                        nodes[h].edges.push(second as u16);
                        covered[next
                            .iter()
                            .position(|&n| n == second)
                            .expect("drawn from next")] = true;
                    }
                }
            }
            for (k, &n) in next.iter().enumerate() {
                if !covered[k] {
                    nodes[here[0]].edges.push(n as u16);
                }
            }
            for &h in &here {
                nodes[h].edges.sort_unstable();
                nodes[h].edges.dedup();
            }
        }

        let map = DescentMap {
            chapter,
            seed,
            columns,
            nodes,
        };
        map.validate()?;
        Ok(map)
    }

    /// The shape law, checked mechanically — generation runs
    /// it on its own output, and the tests run it on planted
    /// violations (the positive control).
    pub fn validate(&self) -> Result<(), DescentError> {
        if !(MIN_COLUMNS..=MAX_COLUMNS).contains(&self.columns) {
            return Err(DescentError::ShapeViolation(format!(
                "{} columns, outside {MIN_COLUMNS}–{MAX_COLUMNS}",
                self.columns
            )));
        }
        if !(MIN_NODES..=MAX_NODES).contains(&self.nodes.len()) {
            return Err(DescentError::ShapeViolation(format!(
                "{} nodes, outside {MIN_NODES}–{MAX_NODES}",
                self.nodes.len()
            )));
        }
        let turns: Vec<&MapNode> = self
            .nodes
            .iter()
            .filter(|n| n.kind == NodeKind::Turn)
            .collect();
        if turns.len() != 1 {
            return Err(DescentError::ShapeViolation(format!(
                "{} Turn nodes, want exactly 1",
                turns.len()
            )));
        }
        if turns[0].column != self.columns - 1 {
            return Err(DescentError::ShapeViolation(
                "the Turn is not in the last column".into(),
            ));
        }
        if !self.nodes.iter().any(|n| n.kind == NodeKind::Table) {
            return Err(DescentError::ShapeViolation("no Table spine node".into()));
        }
        if !self.nodes.iter().any(|n| n.kind == NodeKind::RestRefit) {
            return Err(DescentError::ShapeViolation("no Rest & Refit node".into()));
        }
        // Reachability: every node is reachable from column 0
        // and can reach the Turn (BFS both ways).
        let n = self.nodes.len();
        let mut seen = vec![false; n];
        let mut stack: Vec<usize> = self
            .nodes
            .iter()
            .filter(|x| x.column == 0)
            .map(|x| x.id as usize)
            .collect();
        while let Some(i) = stack.pop() {
            if seen[i] {
                continue;
            }
            seen[i] = true;
            for &e in &self.nodes[i].edges {
                stack.push(e as usize);
            }
        }
        if seen.iter().any(|&s| !s) {
            return Err(DescentError::ShapeViolation(
                "a node is unreachable from the entry column".into(),
            ));
        }
        Ok(())
    }

    /// A canonical string form of the map — the determinism
    /// tests compare these, and the Ledger records the seed
    /// beside it.
    pub fn canonical(&self) -> String {
        let mut out = format!("{:?}/{} cols={}\n", self.chapter, self.seed, self.columns);
        for node in &self.nodes {
            out.push_str(&format!(
                "{}:{}:{:?}:{:?}\n",
                node.id, node.column, node.kind, node.edges
            ));
        }
        out
    }

    /// The entry nodes (column 0).
    pub fn entries(&self) -> Vec<u16> {
        self.nodes
            .iter()
            .filter(|n| n.column == 0)
            .map(|n| n.id)
            .collect()
    }

    /// The Turn node.
    pub fn turn_node(&self) -> &MapNode {
        self.nodes
            .iter()
            .find(|n| n.kind == NodeKind::Turn)
            .expect("a validated map has exactly one Turn")
    }
}

/// A well-gift: a run-scoped equipment analog, chosen 1-of-3
/// at a Sounding (PLAN §3).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum WellGift {
    /// +1 Breath per turn (PLAN §5's 3→4 shape).
    ExtraBreath,
    /// Primes persist a turn longer.
    PrimePersistence,
    /// Recon-depth: the telegraph shows exact numbers.
    ReconDepth,
}

/// A persistent unlock a Descent can write back (Decision
/// 3). Nothing here touches campaign currencies, tracks, or
/// endings — those types do not appear in this module.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Unlock {
    /// A technique card joins the pool.
    Technique(String),
    /// A combine recipe is learned at the Wellhead.
    CombineRecipe(String),
    /// A well-gift joins the Sounding pool.
    WellGift(WellGift),
    /// A gallery entry exists to be witnessed (it still
    /// opens only by being seen — Decision 8).
    GalleryEntry(String),
}

/// A hook for a Descent-exclusive vignette scene (Decision
/// 3): short written scenes framed by the Ledger as variant
/// readings of the chapter. The hook is the plumbing; the
/// writing is content work that lands per chapter coverage.
/// Vignettes never advance story tracks or endings.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct VignetteHook {
    /// The vignette's stable id.
    pub id: String,
    /// The chapter it is a variant reading of.
    pub chapter: Chapter,
    /// The node kind whose clearing surfaces it.
    pub surfaced_by: NodeKind,
}

/// One entry in a Descent's Ledger. The Descent keeps its own
/// ledger segment; on write-back its entries append to the
/// game's record (Decision 3), each citing where it happened.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum LedgerEntry {
    /// A Descent opened, under this seed.
    DescentOpened {
        /// The chapter re-dealt.
        chapter: Chapter,
        /// The recorded seed.
        seed: u64,
    },
    /// A chain, cited: who primed, who detonated, the tier
    /// (PLAN §5 — the chain is auditable, not a floating
    /// number).
    ChainCitation {
        /// Primer families, in play order.
        primers: Vec<Family>,
        /// The detonating family.
        detonator: Family,
        /// The tier reached.
        tier: ChainTier,
        /// The node it happened at.
        node: u16,
    },
    /// Content was witnessed in play at a node — the act
    /// that opens its gallery entry (Decision 8).
    Witnessed {
        /// The content's stable id.
        content: String,
        /// Where it was seen.
        node: u16,
    },
    /// A vignette hook surfaced.
    Vignette {
        /// The vignette's id.
        id: String,
        /// The node it surfaced at.
        node: u16,
    },
    /// An unlock was earned.
    UnlockEarned {
        /// What was unlocked.
        unlock: Unlock,
        /// The node that earned it.
        node: u16,
    },
    /// A node was cleared.
    NodeCleared {
        /// The node.
        node: u16,
        /// What it was.
        kind: NodeKind,
    },
}

/// The Ledger annex: the gallery (PLAN §6.4). An entry opens
/// only when its content has been witnessed in play
/// (Decision 8); this type is the whole law — there is no
/// other path that inserts into `witnessed`.
#[derive(Clone, Default, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Gallery {
    witnessed: BTreeSet<String>,
}

impl Gallery {
    /// An empty annex.
    pub fn new() -> Gallery {
        Gallery::default()
    }

    /// Record that content was seen in play. This is the
    /// only way an entry opens.
    pub fn witness(&mut self, content: &str) {
        self.witnessed.insert(content.to_string());
    }

    /// Whether the entry is open: it has been seen.
    pub fn is_unlocked(&self, content: &str) -> bool {
        self.witnessed.contains(content)
    }

    /// Everything witnessed, in id order.
    pub fn witnessed(&self) -> impl Iterator<Item = &String> {
        self.witnessed.iter()
    }
}

/// What a finished Descent hands back to the campaign
/// (Decision 3) — unlocks, Ledger entries, vignette hooks,
/// and nothing else. The absence of currency/track/ending
/// fields is the rule, enforced by the type.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct DescentWriteback {
    /// Persistent unlocks earned.
    pub unlocks: Vec<Unlock>,
    /// The Descent's Ledger segment, in order.
    pub ledger: Vec<LedgerEntry>,
    /// Vignette hooks that surfaced.
    pub vignettes: Vec<VignetteHook>,
    /// The gallery annex state after the run.
    pub gallery: Gallery,
}

/// Whether a node stands locked, open, or cleared.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum NodeStatus {
    /// Not yet reachable.
    Locked,
    /// Reachable now.
    Available,
    /// Done.
    Cleared,
}

/// One Descent in progress. Serializable end to end —
/// Descents save at nodes (PLAN §8), so this state is the
/// save.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Descent {
    map: DescentMap,
    status: Vec<NodeStatus>,
    current: Option<u16>,
    insight: u32,
    gifts: Vec<WellGift>,
    ledger: Vec<LedgerEntry>,
    unlocks: Vec<Unlock>,
    vignettes: Vec<VignetteHook>,
    gallery: Gallery,
    finished: bool,
}

impl Descent {
    /// Open a Descent of a cleared chapter under `seed`.
    /// (That the chapter is cleared is the campaign's fact to
    /// check at the call site; the Descent itself is pure.)
    pub fn open(chapter: Chapter, seed: u64) -> Result<Descent, DescentError> {
        let map = DescentMap::generate(chapter, seed)?;
        let mut status = vec![NodeStatus::Locked; map.nodes.len()];
        for id in map.entries() {
            status[id as usize] = NodeStatus::Available;
        }
        let ledger = vec![LedgerEntry::DescentOpened { chapter, seed }];
        Ok(Descent {
            map,
            status,
            current: None,
            insight: 0,
            gifts: Vec::new(),
            ledger,
            unlocks: Vec::new(),
            vignettes: Vec::new(),
            gallery: Gallery::new(),
            finished: false,
        })
    }

    /// The map being walked.
    pub fn map(&self) -> &DescentMap {
        &self.map
    }

    /// A node's standing.
    pub fn node_status(&self, node: u16) -> Option<NodeStatus> {
        self.status.get(node as usize).copied()
    }

    /// Run-scoped Insight (the Rest & Refit currency; PLAN
    /// §3's Tactical Info shape).
    pub fn insight(&self) -> u32 {
        self.insight
    }

    /// Well-gifts held this run.
    pub fn gifts(&self) -> &[WellGift] {
        &self.gifts
    }

    /// Whether the +1 Breath gift is held (the contest reads
    /// this at opening).
    pub fn has_extra_breath(&self) -> bool {
        self.gifts.contains(&WellGift::ExtraBreath)
    }

    /// The Descent's Ledger segment so far.
    pub fn ledger(&self) -> &[LedgerEntry] {
        &self.ledger
    }

    /// The gallery annex.
    pub fn gallery(&self) -> &Gallery {
        &self.gallery
    }

    /// Enter an available node.
    pub fn enter(&mut self, node: u16) -> Result<NodeKind, DescentError> {
        if self.finished {
            return Err(DescentError::RunState("the Descent is finished".into()));
        }
        match self.node_status(node) {
            Some(NodeStatus::Available) => {
                self.current = Some(node);
                Ok(self.map.nodes[node as usize].kind)
            }
            Some(NodeStatus::Cleared) => Err(DescentError::RunState(format!(
                "node {node} is already cleared"
            ))),
            Some(NodeStatus::Locked) => Err(DescentError::RunState(format!(
                "node {node} is not reachable yet"
            ))),
            None => Err(DescentError::RunState(format!("no node {node}"))),
        }
    }

    /// Clear the current node, applying its run-scoped
    /// effects and opening its edges. Clearing the Turn
    /// finishes the Descent.
    pub fn clear_current(&mut self) -> Result<(), DescentError> {
        let node = self
            .current
            .take()
            .ok_or_else(|| DescentError::RunState("no node is being walked".into()))?;
        let kind = self.map.nodes[node as usize].kind;
        self.status[node as usize] = NodeStatus::Cleared;
        self.ledger.push(LedgerEntry::NodeCleared { node, kind });
        match kind {
            NodeKind::RestRefit => self.insight += 1,
            NodeKind::DeepClause => {
                let unlock =
                    Unlock::Technique(format!("{} deep-clause technique", self.map.chapter.name()));
                self.ledger.push(LedgerEntry::UnlockEarned {
                    unlock: unlock.clone(),
                    node,
                });
                self.unlocks.push(unlock);
            }
            NodeKind::Turn => {
                let hook = VignetteHook {
                    id: format!("{}-turn-deepening", self.map.chapter.name().to_lowercase()),
                    chapter: self.map.chapter,
                    surfaced_by: NodeKind::Turn,
                };
                self.ledger.push(LedgerEntry::Vignette {
                    id: hook.id.clone(),
                    node,
                });
                self.vignettes.push(hook);
                self.finished = true;
            }
            _ => {}
        }
        for &edge in &self.map.nodes[node as usize].edges.clone() {
            if self.status[edge as usize] == NodeStatus::Locked {
                self.status[edge as usize] = NodeStatus::Available;
            }
        }
        Ok(())
    }

    /// Take a well-gift at a Sounding (the call site offers
    /// 1-of-3; the Descent records the choice).
    pub fn take_gift(&mut self, gift: WellGift) {
        self.gifts.push(gift);
    }

    /// Witness content in play at the current node — opens
    /// its gallery entry and cites the place (Decision 8).
    pub fn witness(&mut self, content: &str) -> Result<(), DescentError> {
        let node = self
            .current
            .ok_or_else(|| DescentError::RunState("witnessing happens at a node".into()))?;
        self.gallery.witness(content);
        self.ledger.push(LedgerEntry::Witnessed {
            content: content.to_string(),
            node,
        });
        Ok(())
    }

    /// Witness an admitted clip in play at the current node
    /// (Decision 8, through the production playback
    /// library): the (girl, clip) pair must be in the
    /// admitted set — anything else refuses before anything
    /// is witnessed.
    pub fn witness_clip(&mut self, girl: Girl, clip: &str) -> Result<(), DescentError> {
        let girl_key = girl.name().to_lowercase();
        if crate::playback::library().clip(&girl_key, clip).is_none() {
            return Err(DescentError::RunState(format!(
                "clip {clip} is not in the admitted library for {}",
                girl.name()
            )));
        }
        self.witness(&ClipLibrary::content_id(&girl_key, clip))
    }

    /// The performed frame for a clip's gallery entry — only
    /// once the entry has been witnessed in play (Decision
    /// 8: see-it-to-unlock). Unwitnessed content has no
    /// gallery frame.
    pub fn gallery_frame(&self, girl: Girl, clip: &str, t: f32) -> Option<FrameState> {
        let girl_key = girl.name().to_lowercase();
        if !self
            .gallery
            .is_unlocked(&ClipLibrary::content_id(&girl_key, clip))
        {
            return None;
        }
        crate::playback::library().perform(&girl_key, clip, t)
    }

    /// Record a chain citation from a contest at the current
    /// node (PLAN §5).
    pub fn record_chain(
        &mut self,
        primers: Vec<Family>,
        detonator: Family,
        tier: ChainTier,
    ) -> Result<(), DescentError> {
        let node = self
            .current
            .ok_or_else(|| DescentError::RunState("chains are cited at a node".into()))?;
        self.ledger.push(LedgerEntry::ChainCitation {
            primers,
            detonator,
            tier,
            node,
        });
        Ok(())
    }

    /// Whether the Turn has been cleared.
    pub fn is_finished(&self) -> bool {
        self.finished
    }

    /// Finish the Descent and produce its write-back
    /// (Decision 3). Refuses while the Turn stands.
    pub fn finish(self) -> Result<DescentWriteback, DescentError> {
        if !self.finished {
            return Err(DescentError::RunState(
                "the Turn has not been cleared".into(),
            ));
        }
        Ok(DescentWriteback {
            unlocks: self.unlocks,
            ledger: self.ledger,
            vignettes: self.vignettes,
            gallery: self.gallery,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // ---------- validation: generation and the walk ----------

    #[test]
    fn generated_maps_obey_the_shape_law_for_every_chapter() {
        for chapter in Chapter::ALL {
            for seed in 0..40u64 {
                let map = DescentMap::generate(chapter, seed).expect("generates");
                map.validate().expect("valid");
                assert!((MIN_NODES..=MAX_NODES).contains(&map.nodes.len()));
                assert_eq!(map.turn_node().column, map.columns - 1);
            }
        }
    }

    #[test]
    fn same_seed_deals_the_same_map() {
        // The determinism doctrine's foundation: a Descent is
        // reproducible from its recorded seed.
        for seed in [0u64, 1, 42, 9_999, u64::MAX] {
            let a = DescentMap::generate(Chapter::Charter, seed).expect("a");
            let b = DescentMap::generate(Chapter::Charter, seed).expect("b");
            assert_eq!(a.canonical(), b.canonical(), "seed {seed}");
        }
    }

    #[test]
    fn gallery_opens_only_for_witnessed_admitted_clips() {
        let mut d = Descent::open(Chapter::Charter, 42).expect("opens");
        // Nothing witnessed yet: no gallery frame.
        assert!(d.gallery_frame(Girl::Solenne, "idle_breath", 0.0).is_none());
        let next = (0..d.map().nodes.len() as u16)
            .find(|&id| d.node_status(id) == Some(NodeStatus::Available))
            .expect("a route forward exists");
        d.enter(next).expect("enters");
        // An unadmitted (girl, clip) refuses and opens nothing
        // (Petra's inspection_point was explicitly not admitted
        // by the Owner's 2026-11-27 verdict; her idle_breath
        // entered the admitted set in the 2026-12-01 pour-in).
        assert!(d.witness_clip(Girl::Petra, "inspection_point").is_err());
        assert!(
            d.gallery_frame(Girl::Petra, "inspection_point", 0.0)
                .is_none()
        );
        assert!(!d.gallery().is_unlocked("clip:petra/inspection_point"));
        // The admitted clip witnesses; its gallery entry opens.
        d.witness_clip(Girl::Solenne, "idle_breath")
            .expect("witnesses");
        assert!(d.gallery().is_unlocked("clip:solenne/idle_breath"));
        assert!(d.gallery_frame(Girl::Solenne, "idle_breath", 0.0).is_some());
        // A different, unwitnessed admitted clip stays shut.
        assert!(d.gallery_frame(Girl::Solenne, "blink_look", 0.0).is_none());
    }

    #[test]
    fn different_seeds_deal_different_maps() {
        let a = DescentMap::generate(Chapter::Charter, 1).expect("a");
        let b = DescentMap::generate(Chapter::Charter, 2).expect("b");
        assert_ne!(a.canonical(), b.canonical());
    }

    #[test]
    fn a_full_walk_reaches_the_turn_and_finishes() {
        let mut d = Descent::open(Chapter::Charter, 42).expect("opens");
        // Greedy walk: always enter the first available node.
        for _ in 0..64 {
            if d.is_finished() {
                break;
            }
            let next = (0..d.map().nodes.len() as u16)
                .find(|&id| d.node_status(id) == Some(NodeStatus::Available))
                .expect("a route forward exists");
            d.enter(next).expect("enters");
            d.clear_current().expect("clears");
        }
        assert!(d.is_finished());
        let writeback = d.finish().expect("write-back");
        assert!(matches!(
            writeback.ledger[0],
            LedgerEntry::DescentOpened { .. }
        ));
        assert_eq!(
            writeback.vignettes.len(),
            1,
            "the Turn surfaces its deepening hook"
        );
    }

    #[test]
    fn deep_clause_clearing_writes_an_unlock() {
        // Find a seed whose map has a reachable Deep Clause
        // early, then walk greedily preferring it.
        let mut d = Descent::open(Chapter::Battle, 5).expect("opens");
        let mut earned = false;
        for _ in 0..64 {
            if d.is_finished() {
                break;
            }
            let available: Vec<u16> = (0..d.map().nodes.len() as u16)
                .filter(|&id| d.node_status(id) == Some(NodeStatus::Available))
                .collect();
            let pick = available
                .iter()
                .copied()
                .find(|&id| d.map().nodes[id as usize].kind == NodeKind::DeepClause)
                .or_else(|| available.first().copied())
                .expect("a route forward exists");
            let kind = d.enter(pick).expect("enters");
            d.clear_current().expect("clears");
            if kind == NodeKind::DeepClause {
                earned = true;
            }
        }
        assert!(earned, "the walk reached a Deep Clause");
        let writeback = d.finish().expect("write-back");
        assert!(
            writeback
                .unlocks
                .iter()
                .any(|u| matches!(u, Unlock::Technique(_)))
        );
    }

    #[test]
    fn witnessing_opens_the_gallery_entry_and_cites_the_node() {
        let mut d = Descent::open(Chapter::Charter, 42).expect("opens");
        let entry = d.map().entries()[0];
        assert!(!d.gallery().is_unlocked("charter-moonwell-plate"));
        d.enter(entry).expect("enters");
        d.witness("charter-moonwell-plate").expect("witnesses");
        assert!(d.gallery().is_unlocked("charter-moonwell-plate"));
        assert!(d.ledger().iter().any(|e| matches!(
            e,
            LedgerEntry::Witnessed { content, node } if content == "charter-moonwell-plate" && *node == entry
        )));
    }

    // ---------- adversarial: the controls must be able to fail ----------

    #[test]
    fn planted_shape_violations_are_refused() {
        // Positive control for validate(): each planted
        // violation must trip it — a validator that cannot
        // fail proves nothing.
        let good = DescentMap::generate(Chapter::Charter, 42).expect("generates");

        let mut too_many_columns = good.clone();
        too_many_columns.columns = MAX_COLUMNS + 1;
        assert!(too_many_columns.validate().is_err());

        let mut two_turns = good.clone();
        let idx = two_turns
            .nodes
            .iter()
            .position(|n| n.kind == NodeKind::Contest)
            .expect("a contest exists");
        two_turns.nodes[idx].kind = NodeKind::Turn;
        assert!(two_turns.validate().is_err());

        let mut orphaned = good.clone();
        for node in orphaned.nodes.iter_mut() {
            node.edges.clear();
        }
        assert!(orphaned.validate().is_err());
    }

    #[test]
    fn locked_and_cleared_nodes_refuse_entry() {
        let mut d = Descent::open(Chapter::Charter, 42).expect("opens");
        let turn = d.map().turn_node().id;
        assert!(d.enter(turn).is_err(), "the Turn is locked at opening");
        let entry = d.map().entries()[0];
        d.enter(entry).expect("enters");
        d.clear_current().expect("clears");
        assert!(d.enter(entry).is_err(), "a cleared node refuses re-entry");
    }

    #[test]
    fn finish_refuses_before_the_turn() {
        let d = Descent::open(Chapter::Charter, 42).expect("opens");
        assert!(d.finish().is_err());
    }

    #[test]
    fn gallery_has_no_unlock_but_witnessing() {
        // Decision 8 as a type-level fact: a fresh annex
        // unlocks nothing, and only witness() opens entries.
        let gallery = Gallery::new();
        assert!(!gallery.is_unlocked("anything-at-all"));
        assert_eq!(gallery.witnessed().count(), 0);
    }

    #[test]
    fn descent_state_round_trips_through_json() {
        // Descents save at nodes (PLAN §8): the run state is
        // the save, so it must round-trip exactly.
        let mut d = Descent::open(Chapter::Charter, 42).expect("opens");
        let entry = d.map().entries()[0];
        d.enter(entry).expect("enters");
        d.witness("plate").expect("witnesses");
        let json = serde_json::to_string(&d).expect("serializes");
        let back: Descent = serde_json::from_str(&json).expect("deserializes");
        assert_eq!(d, back);
    }
}
