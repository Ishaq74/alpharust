//! Jobs de la GUI (génération et tâches de projet) : état partagé, événements rejouables, un seul job actif.

use crate::scaffold::{Event, Framework};
use serde_json::{json, Value};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Instant, SystemTime, UNIX_EPOCH};
use tokio::sync::watch;

/// Nombre maximal de jobs conservés en mémoire.
pub const MAX_JOBS: usize = 20;
/// Événements conservés par job. Au-delà, seules les lignes de journal sont abandonnées (comptées dans
/// `log_dropped`) : le plan, les étapes et la fin du job restent toujours enregistrés.
pub const MAX_EVENTS: usize = 20_000;

/// Verrou tolérant à l'empoisonnement : un panic dans un fil de travail ne doit pas figer toute la GUI.
pub fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

pub fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum JobStatus {
    Running,
    Succeeded,
    Failed,
    Cancelled,
}

impl JobStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            JobStatus::Running => "running",
            JobStatus::Succeeded => "succeeded",
            JobStatus::Failed => "failed",
            JobStatus::Cancelled => "cancelled",
        }
    }
}

pub struct Job {
    pub id: String,
    /// `generate` ou `task:<tâche>` (install, build, check, test, lint, update).
    pub kind: String,
    pub framework: Framework,
    pub name: String,
    pub target: String,
    pub started_at: u64,
    started: Instant,
    pub cancel: Arc<AtomicBool>,
    /// Événements sérialisés (JSON), dans l'ordre d'émission.
    pub events: Mutex<Vec<String>>,
    status: Mutex<JobStatus>,
    pub elapsed_ms: Mutex<Option<u128>>,
    log_dropped: AtomicUsize,
    tick: watch::Sender<usize>,
}

/// Identifiant imprévisible : l'heure (tri lisible) suivie de 8 chiffres hexadécimaux aléatoires.
fn new_id() -> String {
    let mut buf = [0u8; 4];
    if getrandom::fill(&mut buf).is_err() {
        buf = std::process::id().to_le_bytes();
    }
    let rnd: String = buf.iter().map(|b| format!("{b:02x}")).collect();
    format!("{:x}{rnd}", now_secs())
}

impl Job {
    pub fn new(kind: String, framework: Framework, name: String, target: String) -> Arc<Job> {
        let (tick, _) = watch::channel(0usize);
        Arc::new(Job {
            id: new_id(),
            kind,
            framework,
            name,
            target,
            started_at: now_secs(),
            started: Instant::now(),
            cancel: Arc::new(AtomicBool::new(false)),
            events: Mutex::new(Vec::new()),
            status: Mutex::new(JobStatus::Running),
            elapsed_ms: Mutex::new(None),
            log_dropped: AtomicUsize::new(0),
            tick,
        })
    }

    pub fn push(&self, ev: &Event) {
        let Ok(text) = serde_json::to_string(ev) else {
            return;
        };
        let mut events = lock(&self.events);
        if events.len() >= MAX_EVENTS && matches!(ev, Event::Log { .. }) {
            self.log_dropped.fetch_add(1, Ordering::Relaxed);
            return;
        }
        events.push(text);
        let n = events.len();
        drop(events);
        self.tick.send_replace(n);
    }

    pub fn status(&self) -> JobStatus {
        *lock(&self.status)
    }

    pub fn finish(&self, status: JobStatus) {
        *lock(&self.status) = status;
        *lock(&self.elapsed_ms) = Some(self.started.elapsed().as_millis());
        // réveille les flux SSE pour qu'ils constatent la fin
        self.tick.send_modify(|n| *n += 1);
    }

    /// Abonnement aux changements (nombre d'événements) pour le flux SSE.
    pub fn subscribe(&self) -> watch::Receiver<usize> {
        self.tick.subscribe()
    }

    pub fn summary(&self) -> Value {
        json!({
            "id": self.id,
            "kind": self.kind,
            "framework": self.framework.id(),
            "name": self.name,
            "target": self.target,
            "status": self.status().as_str(),
            "started_at": self.started_at,
            "elapsed_ms": *lock(&self.elapsed_ms),
            "events": lock(&self.events).len(),
            "log_dropped": self.log_dropped.load(Ordering::Relaxed),
        })
    }
}

#[derive(Default)]
pub struct Jobs {
    list: Mutex<Vec<Arc<Job>>>,
}

impl Jobs {
    pub fn get(&self, id: &str) -> Option<Arc<Job>> {
        lock(&self.list).iter().find(|j| j.id == id).cloned()
    }

    /// Les jobs, du plus ancien au plus récent.
    pub fn snapshot(&self) -> Vec<Arc<Job>> {
        lock(&self.list).clone()
    }

    /// Enregistre `job` s'il n'y en a pas déjà un en cours ; sinon renvoie le job en cours.
    /// Le contrôle et l'insertion se font sous un seul verrou : deux requêtes simultanées ne peuvent pas
    /// démarrer deux générations dans `sites/`.
    pub fn try_start(&self, job: Arc<Job>) -> Result<(), Arc<Job>> {
        let mut list = lock(&self.list);
        if let Some(running) = list.iter().find(|j| j.status() == JobStatus::Running) {
            return Err(running.clone());
        }
        Self::push_bounded(&mut list, job);
        Ok(())
    }

    fn push_bounded(list: &mut Vec<Arc<Job>>, job: Arc<Job>) {
        list.push(job);
        while list.len() > MAX_JOBS {
            if let Some(i) = list.iter().position(|j| j.status() != JobStatus::Running) {
                list.remove(i);
            } else {
                break;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_one_job_can_run_at_a_time() {
        let jobs = Jobs::default();
        let a = Job::new("generate".into(), Framework::Rust, "a".into(), "t".into());
        let b = Job::new("generate".into(), Framework::Rust, "b".into(), "t".into());
        assert!(jobs.try_start(a.clone()).is_ok());
        let running = jobs.try_start(b.clone()).unwrap_err();
        assert_eq!(running.id, a.id);
        a.finish(JobStatus::Succeeded);
        assert!(jobs.try_start(b).is_ok());
    }

    #[test]
    fn concurrent_starts_never_run_two_jobs() {
        let jobs = Arc::new(Jobs::default());
        let winners: usize = (0..16)
            .map(|i| {
                let jobs = jobs.clone();
                std::thread::spawn(move || {
                    let job = Job::new(
                        "generate".into(),
                        Framework::Rust,
                        i.to_string(),
                        "t".into(),
                    );
                    usize::from(jobs.try_start(job).is_ok())
                })
            })
            .collect::<Vec<_>>()
            .into_iter()
            .map(|h| h.join().unwrap())
            .sum();
        assert_eq!(winners, 1);
    }

    #[test]
    fn ids_are_unique_and_unpredictable_in_shape() {
        let ids: std::collections::HashSet<String> = (0..200).map(|_| new_id()).collect();
        assert_eq!(ids.len(), 200);
    }

    #[test]
    fn history_is_bounded() {
        let jobs = Jobs::default();
        for i in 0..(MAX_JOBS + 5) {
            let job = Job::new(
                "generate".into(),
                Framework::Rust,
                i.to_string(),
                "t".into(),
            );
            job.finish(JobStatus::Succeeded);
            assert!(jobs.try_start(job).is_ok());
        }
        assert_eq!(jobs.snapshot().len(), MAX_JOBS);
    }

    #[test]
    fn log_events_are_capped_but_not_the_rest() {
        let job = Job::new("generate".into(), Framework::Rust, "x".into(), "t".into());
        for _ in 0..(MAX_EVENTS + 10) {
            job.push(&Event::Log {
                index: 0,
                line: "x".into(),
            });
        }
        assert_eq!(lock(&job.events).len(), MAX_EVENTS);
        job.push(&Event::StepEnd {
            index: 0,
            id: "x".into(),
            ok: true,
            fatal: false,
            millis: 1,
            note: None,
        });
        assert_eq!(lock(&job.events).len(), MAX_EVENTS + 1);
        assert_eq!(job.summary()["log_dropped"], 10);
    }
}
