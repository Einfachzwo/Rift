use super::*;
use std::fs;

const MONO: Format = Format {
    rate: 48000,
    channels: 1,
    width: 2,
    float: false,
    mask: 0,
};

fn bytes(samples: &[i16]) -> Vec<u8> {
    samples.iter().flat_map(|x| x.to_le_bytes()).collect()
}

fn packet(at: i64, data: &[i16]) -> Arc<Packet> {
    Arc::new(Packet {
        at,
        pcm: bytes(data),
    })
}

fn extract(buf: &[u8]) -> Vec<i16> {
    buf.as_chunks::<2>()
        .0
        .iter()
        .copied()
        .map(i16::from_le_bytes)
        .collect()
}

#[test]
fn exact_length_gap_overlap_clamp_and_padding() {
    let packets = VecDeque::from([
        packet(-7, &[99]),
        packet(-2, &[1, 2, 3, 4, 5]),
        packet(2, &[5, 6]),
        packet(6, &[8, 9, 10, 11, 12]),
        packet(20, &[66]),
    ]);
    let mut result = vec![];
    write_wav(&mut result, &MONO, packets, 9, 10).unwrap();
    assert_eq!(&result[..4], b"RIFF");
    assert_eq!(&result[8..16], b"WAVEfmt ");
    assert_eq!(&result[36..40], b"data");
    assert_eq!(u32::from_le_bytes(result[4..8].try_into().unwrap()), 56);
    assert_eq!(u32::from_le_bytes(result[40..44].try_into().unwrap()), 20);
    assert_eq!(extract(&result[44..]), [2, 3, 4, 5, 6, 0, 0, 8, 9, 10]);
    result.clear();
    write_wav(
        &mut result,
        &MONO,
        VecDeque::from([packet(2, &[5, 6])]),
        6,
        6,
    )
    .unwrap();
    assert_eq!(extract(&result[44..]), [0, 0, 5, 6, 0, 0]);
}

#[test]
fn long_silent_stereo() {
    let mut data = vec![];
    let f = Format {
        channels: 2,
        rate: 44100,
        ..MONO
    };
    write_wav(&mut data, &f, VecDeque::new(), 96000, 44100 * 12).unwrap();
    assert_eq!(data.len(), 44 + 44100 * 4 * 12);
    assert_eq!(&data[22..24], &[2, 0]);
    assert_eq!(&data[24..28], &44100u32.to_le_bytes());
    assert_eq!(&data[28..32], &(44100u32 * 4).to_le_bytes());
    assert_eq!(&data[32..36], &[4, 0, 16, 0]);
    assert!(data[44..].iter().all(|&x| x == 0));
}

#[test]
fn parse_validates_inputs() {
    unsafe {
        assert!(Format::parse(std::ptr::null()).is_err());
        let mut f = WAVEFORMATEX {
            wFormatTag: 1,
            nChannels: 1,
            nSamplesPerSec: 8000,
            nAvgBytesPerSec: 16000,
            nBlockAlign: 2,
            wBitsPerSample: 16,
            cbSize: 0,
        };
        assert_eq!(Format::parse(&f).unwrap().rate, 8000);
        f.nChannels = 0;
        assert!(Format::parse(&f).is_err());
        f.nChannels = 1;
        f.nBlockAlign = 4;
        assert!(Format::parse(&f).is_err());
        f.wBitsPerSample = 32;
        f.wFormatTag = 3;
        assert!(Format::parse(&f).unwrap().float);
        f.wFormatTag = 0xfffe;
        assert!(Format::parse(&f).is_err());
        f.cbSize = 22;
        let mut e = WAVEFORMATEXTENSIBLE {
            Format: f,
            SubFormat: GUID::from_u128(0x00000003_0000_0010_8000_00aa00389b71),
            ..Default::default()
        };
        assert!(Format::parse(&e.Format).unwrap().float);
        e.SubFormat = GUID::zeroed();
        assert!(Format::parse(&e.Format).is_err());
    }
}

#[test]
fn convert_pcm_formats() {
    let a = bytes(&[i16::MIN, -32767, -1, 0, 1, 123, i16::MAX]);
    assert_eq!(MONO.convert(&a), (a, 1.0));
    for (width, sample) in [
        (1, vec![192]),
        (3, vec![48, 0, 64]),
        (4, vec![48, 48, 0, 64]),
    ] {
        let f = Format { width, ..MONO };
        assert_eq!(f.convert(&sample), (bytes(&[16384]), 0.5));
    }
    let f = Format {
        width: 4,
        float: true,
        channels: 2,
        ..MONO
    };
    let data: Vec<u8> = [-1.1f32, 0.125, 1.5, 0., f32::NAN, f32::INFINITY]
        .into_iter()
        .flat_map(|x| x.to_le_bytes())
        .collect();
    assert_eq!(
        f.convert(&data),
        (bytes(&[i16::MIN, 4096, i16::MAX, 0, 0, 0]), 1.0)
    );
    let surround = Format {
        channels: 6,
        mask: 0x3f,
        ..MONO
    };
    let v = surround.convert(&bytes(&[1000, -1000, 1000, 30000, 0, 0]));
    assert_eq!(extract(&v.0), [1707, -293]);
}

#[test]
fn retention_and_peak() {
    let mut r = Ring::default();
    for i in 0..100_000 {
        r.trim(i * 480 - 144000, MONO.stride());
        r.push(
            Packet {
                at: i * 480,
                pcm: vec![0; 960],
            },
            0.7,
        );
        assert!(r.packets.len() <= 301);
    }
    assert!(r.level(Instant::now()) <= 0.7);
    assert_eq!(r.level(Instant::now() + Duration::from_secs(1)), 0.);
    assert_eq!(r.packets.len(), 301);
    r.trim(100_000 * 480, MONO.stride());
    assert!(r.packets.is_empty());
}

#[test]
fn continuity_and_discontinuity() {
    assert_eq!(packet_position(478, Some(480), 48000, 0), 480);
    assert_eq!(packet_position(495, Some(480), 48000, 0), 480);
    assert_eq!(packet_position(478, Some(480), 48000, 1), 478);
    assert_eq!(packet_position(1200, Some(480), 48000, 0), 1200);
}

#[test]
fn no_live_capture_public_endpoints() {
    fn send_sync<T: Send + Sync>() {}
    send_sync::<Audio>();
    let stop = event(true).unwrap();
    let quit = stop.try_clone().unwrap();
    let (tx, rx) = mpsc::channel();
    let worker = thread::spawn(move || {
        let status =
            unsafe { WaitForMultipleObjects(&[HANDLE(quit.as_raw_handle())], false, 2500) };
        tx.send(status.0).unwrap();
    });
    let origin = Instant::now() - Duration::from_secs(3);
    let a = Audio(Arc::new(Capture {
        format: MONO,
        origin,
        ring: Arc::new(Mutex::new(Ring::default())),
        stop,
        thread: Some(worker),
    }));
    a.0.ring
        .lock()
        .unwrap()
        .packets
        .push_back(packet(48000 + 1200, &[3141]));
    let b = a.clone();
    drop(a);
    assert!(b.error().is_none());
    assert!(rx.try_recv().is_err());
    let path = std::env::temp_dir().join(format!("rift-impulse-{}.wav", std::process::id()));
    File::create_new(&path).unwrap();
    let end = origin + Duration::from_millis(1250);
    for d in [f64::NAN, f64::INFINITY, -1.0, 0.0, 1e15] {
        assert!(b.wav(end, d, &path).is_err());
    }
    b.wav(end, 0.25, &path).unwrap();
    let buf = fs::read(&path).unwrap();
    fs::remove_file(&path).unwrap();
    assert_eq!(buf.len(), 44 + 24000);
    assert_eq!(
        extract(&buf[44..]).iter().position(|&s| s == 3141),
        Some(1200)
    );
    drop(b);
    assert_eq!(rx.recv().unwrap(), WAIT_OBJECT_0.0);
}
