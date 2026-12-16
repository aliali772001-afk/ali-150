use super::*;
use std::collections::VecDeque;
use std::hash::{Hash, Hasher};
use std::sync::{Arc, Condvar, Mutex};

/// Visible photos go to the front; background preparation (size 0) to the back.
pub type Queue = Arc<(Mutex<VecDeque<Job>>, Condvar)>;

pub fn push(q: &Queue, job: Job) {
    let mut list = q.0.lock().unwrap();
    if job.1 == 0 { list.push_back(job) } else { list.push_front(job) }
    q.1.notify_one();
}

fn thumb(path: &Path, dir: Option<&Path>) -> Option<egui::ColorImage> {
    let meta = std::fs::metadata(path).ok()?;
    let mut h = std::collections::hash_map::DefaultHasher::new();
    (path, meta.len(), meta.modified().ok()).hash(&mut h);
    let file = dir.map(|d| d.join(format!("{:x}.jpg", h.finish())));
    if let Some(img) = file.as_ref().and_then(|f| decode(f, 256)) {
        return Some(img);
    }
    let img = decode(path, 256)?;
    if let Some(f) = file {
        let rgba: Vec<u8> = img.pixels.iter().flat_map(|p| [p.r(), p.g(), p.b()]).collect();
        let _ = image::save_buffer(f, &rgba, img.size[0] as u32, img.size[1] as u32, image::ExtendedColorType::Rgb8);
    }
    Some(img)
}

pub fn start(ctx: egui::Context, dir: Option<PathBuf>) -> (Queue, Receiver<Done>) {
    let q: Queue = Default::default();
    let (tx, rx) = channel();
    if let Some(d) = &dir { let _ = std::fs::create_dir_all(d); }
    let n = std::thread::available_parallelism().map_or(4, |n| n.get()).saturating_sub(1).clamp(2, 6);
    for _ in 0..n {
        let (q, tx, ctx, dir) = (q.clone(), tx.clone(), ctx.clone(), dir.clone());
        std::thread::spawn(move || loop {
            let job = {
                let mut list = q.0.lock().unwrap();
                while list.is_empty() { list = q.1.wait(list).unwrap(); }
                list.pop_front().unwrap()
            };
            let img = if job.1 > 256 { decode(&job.0, job.1) } else { thumb(&job.0, dir.as_deref()) };
            if job.1 > 0 {
                if tx.send((job, img)).is_err() { break; }
                ctx.request_repaint();
            }
        });
    }
    (q, rx)
}
