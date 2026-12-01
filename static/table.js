import { h } from 'https://esm.sh/preact';
import { useState, useEffect } from 'https://esm.sh/preact/hooks';
import htm from 'https://esm.sh/htm';

const html = htm.bind(h);

const get_date = () => {
    const now = new Date();

    return new Intl.DateTimeFormat(undefined, { dateStyle: 'medium', timeStyle: 'short' }).format(now);
};

function Clock({updated, setStale}) {
    const [clock, setClock] = useState(get_date());

    useEffect(() => {
        const EXTRA_SECS = 5;
        const secs = (60 - new Date().getSeconds()) % 60 + EXTRA_SECS;
        let timer;

        setTimeout(() => {
            setClock(get_date());
            setStale(true);

            timer = setInterval(() => {
                setClock(get_date());
                setStale(true);
            }, 60 * 1000);
        }, secs * 1000);

        return () => clearInterval(timer);
    }, []);

    const hours = Math.floor(updated / 60).toString().padStart(2, 0)
    const mins = (updated % 60).toString().padStart(2, 0);

    return html`<caption class="clock">${clock} (actualitzat ${hours}:${mins})</caption>`;
}

function Table({stop}) {
    const [data, setData] = useState([]);
    const [stale, setStale] = useState(false);

    useEffect(async () => {
        setData([]); // Don't show stale data while we're loading

        const res = await fetch(`/api/${stop}`);
        if (!res.ok) {
            console.log('no data');
            return;
        }

        const json = await res.json();
        setData(json);
    }, [stop, stale]);

    const rows = data.map(({headsign, time, track, line}) => html`
        <tr>
            <td>${headsign}</td>
            <td>${time.hour}:${time.minute.toString().padStart(2, '0')}</td>
            <td>${track || ''} ${line || ''}</td>
        </tr>`);

    const fallback = html`
        <tr><td></td></tr>`;

    return html`
        <table>
            <${Clock} updated=${0} setStale=${val => setStale(val)} />
            <tr>
                <th>Destinació</th>
                <th>Hora</th>
                <th>Línia, via</th>
            </tr>
            ${data.length ? rows : fallback}
        </table>`;
}

export default Table;
