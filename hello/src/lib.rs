use std::{
    sync::{Arc, Mutex, mpsc},
    thread,
};

pub struct ThreadPool {
    workers: Vec<Worker>,
    sender: mpsc::Sender<Job>,
}

type Job = Box<dyn FnOnce() + Send + 'static>;//type alias for the closure type being executed

impl ThreadPool {
    /// Create a new ThreadPool.
    ///
    /// The size is the number of threads in the pool.
    ///
    /// # Panics
    ///
    /// The `new` function will panic if the size is zero.
    pub fn new(size: usize) -> ThreadPool {
        assert!(size > 0);

        let (sender, receiver) = mpsc::channel();

        let receiver = Arc::new(Mutex::new(receiver));

        let mut workers = Vec::with_capacity(size); //preallocates compared to Vec::new

        for id in 0..size {
            workers.push(
                Worker::new(id, Arc::clone(&receiver))
            );
        }

        ThreadPool { workers, sender }
    } //Alternatively, pub fn build(size: usize) -> Result<ThreadPool, PoolCreationError>

    pub fn execute<F>(&self, f: F)
    where
        F: FnOnce() + Send + 'static,
    {
        let job = Box::new(f);

        self.sender.send(job).unwrap();//does not need handling, failure case impossible
    }
}

struct Worker {
    id: usize,
    thread: thread::JoinHandle<Arc<Mutex<mpsc::Receiver<Job>>>>,
}

impl Worker {
    fn new(id: usize, receiver: Arc<Mutex<mpsc::Receiver<Job>>>) -> Worker {
        let thread = thread::spawn(move || {
            loop {
                let job = receiver
                    .lock()
                    .unwrap()//TODO: handle mutex lock aquisition failure with expect
                    .recv()
                    .unwrap();//TODO: handle thread shutdown potential error
                //lock is dropped here, as it is an intermediate value, so other workers can receive jobs too
                println!("Worker {id} got a job; executing.");
                job();
            }
        }); //TODO: handle properly with std::thread::Builder
        Worker { id, thread }
    }
}
